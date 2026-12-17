use argon2::{
    Argon2,
    password_hash::{
        PasswordHash, PasswordHasher, PasswordVerifier, SaltString,
        rand_core::OsRng as PasswordOsRng,
    },
};
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use chrono::{DateTime, Duration, Utc};
use rand::{RngCore, rngs::OsRng};
use sha2::{Digest, Sha256};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::shared::clock::{InvalidTimezone, current_learning_date as compute_learning_date};
use crate::shared::error::FieldError;
use crate::shared::id::new_id;

use super::cookies::SESSION_TTL_DAYS;
use super::error::AccountsError;
use super::model::{
    AccountResponse, CurrentUser, IssuedSession, LoginRequest, RegisterRequest,
    UpdateAccountRequest, User,
};
use super::repo::{self, AuthRow, UserRow};

const PASSWORD_MIN_CHARS: usize = 8;
const PASSWORD_MAX_CHARS: usize = 128;
const EMAIL_MAX_LEN: usize = 254;
const EMAIL_LOCAL_PART_MAX_LEN: usize = 64;
const DISPLAY_NAME_MAX_CHARS: usize = 80;
const TOKEN_BYTES: usize = 32;

struct SessionMaterial {
    session_id: Uuid,
    raw_token: String,
    token_hash: Vec<u8>,
    csrf_token: String,
}

impl SessionMaterial {
    fn generate() -> Self {
        let raw_token = random_token();
        let token_hash = hash_token(&raw_token);

        Self {
            session_id: new_id(),
            raw_token,
            token_hash,
            csrf_token: random_token(),
        }
    }
}

pub async fn register(
    pool: &PgPool,
    request: RegisterRequest,
) -> Result<IssuedSession, AccountsError> {
    let mut errors = Vec::new();

    let email = match validate_email(request.email.as_deref()) {
        Ok(email) => Some(email),
        Err(error) => {
            errors.push(error);
            None
        }
    };
    let password = match validate_password(request.password.as_deref()) {
        Ok(password) => Some(password.to_owned()),
        Err(error) => {
            errors.push(error);
            None
        }
    };
    let timezone = match validate_timezone(request.timezone.as_deref()) {
        Ok(timezone) => Some(timezone),
        Err(error) => {
            errors.push(error);
            None
        }
    };
    let display_name = match email.as_deref() {
        Some(email) => match resolve_display_name(request.display_name.as_deref(), email) {
            Ok(display_name) => Some(display_name),
            Err(error) => {
                errors.push(error);
                None
            }
        },
        None => None,
    };

    if !errors.is_empty() {
        return Err(AccountsError::Validation(errors));
    }

    let email = email.expect("email is validated before error handling");
    let password = password.expect("password is validated before error handling");
    let timezone = timezone.expect("timezone is validated before error handling");
    let display_name = display_name.expect("display name is validated before error handling");

    let now = Utc::now();
    let password_hash = hash_password(&password)?;
    let user_id = new_id();
    let user_row = UserRow {
        id: user_id,
        email,
        password_hash,
        display_name,
        timezone,
        created_at: now,
        updated_at: now,
    };

    let mut transaction = pool.begin().await?;
    if let Err(error) = repo::insert_user(&mut transaction, &user_row).await {
        if is_unique_violation(&error) {
            return Err(AccountsError::EmailTaken);
        }
        return Err(AccountsError::Database(error));
    }
    let session = insert_new_session(&mut transaction, user_id, now).await?;
    transaction.commit().await?;

    let current_learning_date = compute_learning_date_or_internal(&user_row.timezone, now)?;

    Ok(IssuedSession {
        user: user_from_row(&user_row),
        session_token: session.raw_token,
        csrf_token: session.csrf_token,
        current_learning_date,
    })
}

pub async fn login(pool: &PgPool, request: LoginRequest) -> Result<IssuedSession, AccountsError> {
    let mut errors = Vec::new();

    let email = match validate_email(request.email.as_deref()) {
        Ok(email) => Some(email),
        Err(error) => {
            errors.push(error);
            None
        }
    };
    let password = match request.password.as_deref() {
        Some(password) if !password.is_empty() => Some(password),
        _ => {
            errors.push(FieldError::new("password", "请输入密码"));
            None
        }
    };

    if !errors.is_empty() {
        return Err(AccountsError::Validation(errors));
    }

    let email = email.expect("email is validated before error handling");
    let password = password.expect("password is validated before error handling");

    let user = repo::find_user_by_email(pool, &email)
        .await?
        .ok_or(AccountsError::InvalidCredentials)?;
    verify_password(password, &user.password_hash)?;

    let now = Utc::now();
    let mut transaction = pool.begin().await?;
    let session = insert_new_session(&mut transaction, user.id, now).await?;
    transaction.commit().await?;

    let current_learning_date = compute_learning_date_or_internal(&user.timezone, now)?;

    Ok(IssuedSession {
        user: user_from_row(&user),
        session_token: session.raw_token,
        csrf_token: session.csrf_token,
        current_learning_date,
    })
}

pub async fn authenticate(pool: &PgPool, raw_token: &str) -> Result<CurrentUser, AccountsError> {
    let now = Utc::now();
    let token_hash = hash_token(raw_token);
    let row = repo::find_auth_by_token_hash(pool, &token_hash, now)
        .await?
        .ok_or(AccountsError::Unauthorized)?;

    Ok(CurrentUser {
        user: user_from_auth_row(&row),
        session_id: row.session_id,
        csrf_token: row.csrf_token,
    })
}

pub async fn logout(pool: &PgPool, session_id: Uuid, user_id: Uuid) -> Result<(), AccountsError> {
    repo::delete_session(pool, session_id, user_id).await?;
    Ok(())
}

pub async fn update_account(
    pool: &PgPool,
    user_id: Uuid,
    request: UpdateAccountRequest,
) -> Result<AccountResponse, AccountsError> {
    let mut errors = Vec::new();
    let mut has_change = false;

    let display_name = match request.display_name {
        Some(raw) => {
            has_change = true;
            match validate_display_name_update(&raw) {
                Ok(name) => Some(name),
                Err(error) => {
                    errors.push(error);
                    None
                }
            }
        }
        None => None,
    };
    let timezone = match request.timezone {
        Some(raw) => {
            has_change = true;
            match validate_timezone(Some(&raw)) {
                Ok(timezone) => Some(timezone),
                Err(error) => {
                    errors.push(error);
                    None
                }
            }
        }
        None => None,
    };

    if !has_change {
        errors.push(FieldError::new("body", "至少需要修改一个字段"));
    }
    if !errors.is_empty() {
        return Err(AccountsError::Validation(errors));
    }

    let current = repo::find_user_by_id(pool, user_id)
        .await?
        .ok_or(AccountsError::Unauthorized)?;
    let display_name = display_name.unwrap_or(current.display_name);
    let timezone = timezone.unwrap_or(current.timezone);
    let now = Utc::now();
    let updated = repo::update_user(pool, user_id, &display_name, &timezone, now)
        .await?
        .ok_or(AccountsError::Unauthorized)?;
    let current_learning_date = compute_learning_date_or_internal(&updated.timezone, now)?;

    Ok(AccountResponse {
        user: user_from_row(&updated),
        current_learning_date,
    })
}

async fn insert_new_session(
    connection: &mut PgConnection,
    user_id: Uuid,
    now: DateTime<Utc>,
) -> Result<SessionMaterial, AccountsError> {
    let session = SessionMaterial::generate();
    let expires_at = now + Duration::days(SESSION_TTL_DAYS);

    repo::insert_session(
        connection,
        session.session_id,
        user_id,
        &session.token_hash,
        &session.csrf_token,
        expires_at,
        now,
        now,
    )
    .await?;

    Ok(session)
}

fn compute_learning_date_or_internal(
    timezone: &str,
    now: DateTime<Utc>,
) -> Result<String, AccountsError> {
    compute_learning_date(timezone, now).map_err(|InvalidTimezone(value)| {
        AccountsError::internal(format!("invalid timezone: {value}"))
    })
}

fn hash_password(password: &str) -> Result<String, AccountsError> {
    let salt = SaltString::generate(&mut PasswordOsRng);
    let hash = Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map_err(|error| AccountsError::internal(format!("password hashing failed: {error}")))?;

    Ok(hash.to_string())
}

fn verify_password(password: &str, encoded_hash: &str) -> Result<(), AccountsError> {
    let hash = PasswordHash::new(encoded_hash).map_err(|error| {
        AccountsError::internal(format!("stored password hash is invalid: {error}"))
    })?;

    match Argon2::default().verify_password(password.as_bytes(), &hash) {
        Ok(()) => Ok(()),
        Err(argon2::password_hash::Error::Password) => Err(AccountsError::InvalidCredentials),
        Err(error) => Err(AccountsError::internal(format!(
            "password verification failed: {error}"
        ))),
    }
}

fn random_token() -> String {
    let mut bytes = [0_u8; TOKEN_BYTES];
    let mut rng = OsRng;
    rng.fill_bytes(&mut bytes);
    URL_SAFE_NO_PAD.encode(bytes)
}

fn hash_token(raw_token: &str) -> Vec<u8> {
    Sha256::digest(raw_token.as_bytes()).to_vec()
}

fn is_unique_violation(error: &sqlx::Error) -> bool {
    error
        .as_database_error()
        .is_some_and(|database_error| database_error.is_unique_violation())
}

fn user_from_row(row: &UserRow) -> User {
    User {
        id: row.id,
        email: row.email.clone(),
        display_name: row.display_name.clone(),
        timezone: row.timezone.clone(),
        created_at: row.created_at,
        updated_at: row.updated_at,
    }
}

fn user_from_auth_row(row: &AuthRow) -> User {
    User {
        id: row.user_id,
        email: row.email.clone(),
        display_name: row.display_name.clone(),
        timezone: row.timezone.clone(),
        created_at: row.created_at,
        updated_at: row.updated_at,
    }
}

fn validate_email(raw: Option<&str>) -> Result<String, FieldError> {
    let Some(raw) = raw else {
        return Err(FieldError::new("email", "请填写邮箱"));
    };
    let email = raw.trim().to_lowercase();

    if email.is_empty() {
        return Err(FieldError::new("email", "请填写邮箱"));
    }
    if email.len() > EMAIL_MAX_LEN || !is_valid_email(&email) {
        return Err(FieldError::new("email", "请输入有效的邮箱地址"));
    }

    Ok(email)
}

fn is_valid_email(email: &str) -> bool {
    let Some((local_part, domain)) = email.split_once('@') else {
        return false;
    };

    if local_part.is_empty()
        || local_part.len() > EMAIL_LOCAL_PART_MAX_LEN
        || domain.is_empty()
        || domain.len() > 253
        || domain.contains('@')
    {
        return false;
    }

    let local_valid = local_part.bytes().all(|byte| {
        byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'%' | b'+' | b'-')
    });
    if !local_valid
        || local_part.starts_with('.')
        || local_part.ends_with('.')
        || local_part.contains("..")
    {
        return false;
    }

    if !domain.contains('.') || domain.starts_with('.') || domain.ends_with('.') {
        return false;
    }

    domain.split('.').all(|label| {
        !label.is_empty()
            && label.len() <= 63
            && label
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
            && !label.starts_with('-')
            && !label.ends_with('-')
    })
}

fn validate_password(raw: Option<&str>) -> Result<&str, FieldError> {
    let Some(password) = raw else {
        return Err(FieldError::new("password", "请填写密码"));
    };
    let length = password.chars().count();

    if !(PASSWORD_MIN_CHARS..=PASSWORD_MAX_CHARS).contains(&length) {
        return Err(FieldError::new("password", "密码长度需为 8–128 个字符"));
    }

    Ok(password)
}

fn validate_timezone(raw: Option<&str>) -> Result<String, FieldError> {
    let Some(raw) = raw else {
        return Err(FieldError::new("timezone", "请填写 IANA 时区"));
    };
    let timezone = raw.trim();

    if timezone.is_empty() || timezone.len() > 64 {
        return Err(FieldError::new("timezone", "请输入有效的 IANA 时区"));
    }

    crate::shared::clock::parse_timezone(timezone)
        .map_err(|_| FieldError::new("timezone", "请输入有效的 IANA 时区"))?;

    Ok(timezone.to_owned())
}

fn resolve_display_name(raw: Option<&str>, email: &str) -> Result<String, FieldError> {
    let default_name = email
        .split_once('@')
        .map(|(local_part, _)| local_part)
        .unwrap_or(email);

    match raw.map(str::trim) {
        None | Some("") => Ok(default_name.chars().take(DISPLAY_NAME_MAX_CHARS).collect()),
        Some(name) if name.chars().count() > DISPLAY_NAME_MAX_CHARS => {
            Err(FieldError::new("displayName", "显示名长度需为 1–80 个字符"))
        }
        Some(name) => Ok(name.to_owned()),
    }
}

fn validate_display_name_update(raw: &str) -> Result<String, FieldError> {
    let name = raw.trim();
    if name.is_empty() || name.chars().count() > DISPLAY_NAME_MAX_CHARS {
        return Err(FieldError::new("displayName", "显示名长度需为 1–80 个字符"));
    }

    Ok(name.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_email_and_resolves_display_name() {
        let email = validate_email(Some(" Alice@Example.COM ")).expect("valid email");
        assert_eq!(email, "alice@example.com");
        assert_eq!(resolve_display_name(None, &email).unwrap(), "alice");
        assert_eq!(resolve_display_name(Some("   "), &email).unwrap(), "alice");
        assert_eq!(
            resolve_display_name(Some("Alice"), &email).unwrap(),
            "Alice"
        );
    }

    #[test]
    fn rejects_invalid_registration_fields() {
        assert!(validate_email(Some("not-an-email")).is_err());
        assert!(validate_email(Some("alice@")).is_err());
        assert!(validate_password(Some("short")).is_err());
        assert!(validate_timezone(Some("Mars/Olympus")).is_err());
        assert!(validate_timezone(Some("Asia/Shanghai")).is_ok());
    }
}
