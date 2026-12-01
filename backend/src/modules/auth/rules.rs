use crate::shared::{AppError, AppResult};

const MAX_EMAIL_LENGTH: usize = 320;
const MIN_PASSWORD_LENGTH: usize = 8;
const MAX_PASSWORD_BYTES: usize = 72;

/// 注册邮箱只做形态校验：数据库只保证非空与唯一，`a@` 这类值目前也能注册。
pub fn validate_email(email: &str) -> AppResult<()> {
    let email = email.trim();

    if email.is_empty()
        || email.chars().count() > MAX_EMAIL_LENGTH
        || email.chars().any(char::is_whitespace)
    {
        return Err(AppError::Validation("邮箱格式不正确".to_string()));
    }

    let Some((local, domain)) = email.split_once('@') else {
        return Err(AppError::Validation("邮箱格式不正确".to_string()));
    };

    if local.is_empty() || domain.is_empty() || domain.contains('@') {
        return Err(AppError::Validation("邮箱格式不正确".to_string()));
    }

    Ok(())
}

/// bcrypt 只处理前 72 字节，超出部分会被静默截断，因此这里提前拒绝。
pub fn validate_password(password: &str) -> AppResult<()> {
    if password.chars().count() < MIN_PASSWORD_LENGTH {
        return Err(AppError::Validation(format!(
            "密码长度不能少于 {MIN_PASSWORD_LENGTH} 个字符"
        )));
    }

    if password.len() > MAX_PASSWORD_BYTES {
        return Err(AppError::Validation(format!(
            "密码长度不能超过 {MAX_PASSWORD_BYTES} 字节"
        )));
    }

    Ok(())
}

pub fn validate_register(email: &str, password: &str) -> AppResult<()> {
    validate_email(email)?;
    validate_password(password)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_valid_email() {
        assert!(validate_email("alice@example.com").is_ok());
        assert!(validate_email("  alice@example.com  ").is_ok());
    }

    #[test]
    fn rejects_malformed_email() {
        for email in [
            "",
            "alice",
            "a@",
            "@example.com",
            "a@@example.com",
            "a b@example.com",
        ] {
            assert!(validate_email(email).is_err(), "{email} 应被拒绝");
        }
    }

    #[test]
    fn rejects_short_password() {
        assert!(validate_password("short").is_err());
        assert!(validate_password("1234567").is_err());
    }

    #[test]
    fn accepts_minimum_length_password() {
        assert!(validate_password("12345678").is_ok());
    }

    #[test]
    fn rejects_password_over_bcrypt_limit() {
        assert!(validate_password(&"a".repeat(73)).is_err());
    }
}
