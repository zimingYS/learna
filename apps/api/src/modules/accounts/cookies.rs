use axum::http::{HeaderMap, HeaderValue, header::COOKIE};

/// Cookie name used by the browser session.
pub const SESSION_COOKIE_NAME: &str = "learna_session";

/// Server-side session lifetime in days.
pub const SESSION_TTL_DAYS: i64 = 30;

const SESSION_MAX_AGE_SECONDS: u64 = 60 * 60 * 24 * 30;

fn cookie_header(value: String) -> HeaderValue {
    HeaderValue::from_str(&value).expect("generated session cookie contains only safe ASCII")
}

/// Extract the raw session token from the request's cookie header.
pub fn session_token_from_headers(headers: &HeaderMap) -> Option<String> {
    for cookie_header in headers.get_all(COOKIE) {
        let Ok(header) = cookie_header.to_str() else {
            continue;
        };

        for pair in header.split(';') {
            let Some((name, value)) = pair.trim().split_once('=') else {
                continue;
            };
            if name == SESSION_COOKIE_NAME && !value.is_empty() {
                return Some(value.to_owned());
            }
        }
    }

    None
}

/// Build the `Set-Cookie` header for a newly issued session.
pub fn session_cookie_header(token: &str, secure: bool) -> HeaderValue {
    let mut value = format!(
        "{SESSION_COOKIE_NAME}={token}; HttpOnly; SameSite=Lax; Path=/; Max-Age={SESSION_MAX_AGE_SECONDS}"
    );
    if secure {
        value.push_str("; Secure");
    }
    cookie_header(value)
}

/// Build the `Set-Cookie` header that removes the browser session.
pub fn clear_session_cookie_header(secure: bool) -> HeaderValue {
    let mut value = format!(
        "{SESSION_COOKIE_NAME}=; HttpOnly; SameSite=Lax; Path=/; Max-Age=0; Expires=Thu, 01 Jan 1970 00:00:00 GMT"
    );
    if secure {
        value.push_str("; Secure");
    }
    cookie_header(value)
}
