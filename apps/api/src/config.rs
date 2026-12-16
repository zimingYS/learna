use std::{fmt, net::SocketAddr};

use thiserror::Error;

/// Runtime configuration loaded from the environment.
#[derive(Clone)]
pub struct AppConfig {
    pub database_url: String,
    pub api_bind: SocketAddr,
    pub cookie_secure: bool,
    pub ai: AiProviderConfig,
}

/// AI provider settings. The provider is not called until the AI stage.
#[derive(Clone, Debug)]
pub enum AiProviderConfig {
    Unconfigured,
    Mock,
    OpenAi {
        base_url: String,
        api_key: SecretString,
        model: String,
    },
}

/// A secret value that never prints itself.
#[derive(Clone, PartialEq, Eq)]
pub struct SecretString(String);

impl SecretString {
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for SecretString {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("[redacted]")
    }
}

impl fmt::Debug for AppConfig {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("AppConfig")
            .field("database_url", &"[redacted]")
            .field("api_bind", &self.api_bind)
            .field("cookie_secure", &self.cookie_secure)
            .field("ai", &self.ai)
            .finish()
    }
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ConfigError {
    #[error("missing required environment variable: {0}")]
    Missing(&'static str),
    #[error("invalid {name}: {message}")]
    Invalid { name: &'static str, message: String },
}

impl AppConfig {
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_source(|key| std::env::var(key).ok())
    }

    fn from_source<F>(get: F) -> Result<Self, ConfigError>
    where
        F: Fn(&str) -> Option<String>,
    {
        let database_url = required(&get, "DATABASE_URL")?;
        let api_bind = value(&get, "API_BIND")
            .unwrap_or_else(|| "127.0.0.1:8080".to_owned())
            .parse::<SocketAddr>()
            .map_err(|_| ConfigError::Invalid {
                name: "API_BIND",
                message: "must be a socket address such as 127.0.0.1:8080".to_owned(),
            })?;
        let cookie_secure = parse_bool(&get, "COOKIE_SECURE", false)?;
        let ai = AiProviderConfig::from_source(&get)?;

        Ok(Self {
            database_url,
            api_bind,
            cookie_secure,
            ai,
        })
    }
}

impl AiProviderConfig {
    fn from_source<F>(get: &F) -> Result<Self, ConfigError>
    where
        F: Fn(&str) -> Option<String>,
    {
        match value(get, "AI_PROVIDER").as_deref() {
            None => Ok(Self::Unconfigured),
            Some("mock") => Ok(Self::Mock),
            Some("openai") => {
                let base_url = required(get, "AI_BASE_URL")?;
                if !(base_url.starts_with("http://") || base_url.starts_with("https://")) {
                    return Err(ConfigError::Invalid {
                        name: "AI_BASE_URL",
                        message: "must start with http:// or https://".to_owned(),
                    });
                }

                let api_key = required(get, "AI_API_KEY")?;
                let model = required(get, "AI_MODEL")?;
                Ok(Self::OpenAi {
                    base_url: base_url.trim_end_matches('/').to_owned(),
                    api_key: SecretString::new(api_key),
                    model,
                })
            }
            Some(_) => Err(ConfigError::Invalid {
                name: "AI_PROVIDER",
                message: "expected one of: mock, openai".to_owned(),
            }),
        }
    }
}

fn value<F>(get: &F, key: &str) -> Option<String>
where
    F: Fn(&str) -> Option<String>,
{
    get(key)
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
}

fn required<F>(get: &F, key: &'static str) -> Result<String, ConfigError>
where
    F: Fn(&str) -> Option<String>,
{
    value(get, key).ok_or(ConfigError::Missing(key))
}

fn parse_bool<F>(get: &F, key: &'static str, default: bool) -> Result<bool, ConfigError>
where
    F: Fn(&str) -> Option<String>,
{
    match value(get, key) {
        None => Ok(default),
        Some(raw) => match raw.to_ascii_lowercase().as_str() {
            "true" | "1" => Ok(true),
            "false" | "0" => Ok(false),
            _ => Err(ConfigError::Invalid {
                name: key,
                message: "expected true/false or 1/0".to_owned(),
            }),
        },
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;

    fn config_from(pairs: &[(&str, &str)]) -> Result<AppConfig, ConfigError> {
        let values: HashMap<&str, &str> = pairs.iter().copied().collect();
        AppConfig::from_source(|key| values.get(key).map(|value| (*value).to_owned()))
    }

    #[test]
    fn applies_defaults_for_optional_values() {
        let config =
            config_from(&[("DATABASE_URL", "postgres://localhost/learna")]).expect("valid config");

        assert_eq!(config.api_bind, "127.0.0.1:8080".parse().unwrap());
        assert!(!config.cookie_secure);
        assert!(matches!(config.ai, AiProviderConfig::Unconfigured));
    }

    #[test]
    fn requires_database_url() {
        assert!(matches!(
            config_from(&[]),
            Err(ConfigError::Missing("DATABASE_URL"))
        ));
    }

    #[test]
    fn rejects_invalid_optional_values() {
        let bind = config_from(&[
            ("DATABASE_URL", "postgres://localhost/learna"),
            ("API_BIND", "not-an-address"),
        ]);
        assert!(matches!(
            bind,
            Err(ConfigError::Invalid {
                name: "API_BIND",
                ..
            })
        ));

        let cookie = config_from(&[
            ("DATABASE_URL", "postgres://localhost/learna"),
            ("COOKIE_SECURE", "sometimes"),
        ]);
        assert!(matches!(
            cookie,
            Err(ConfigError::Invalid {
                name: "COOKIE_SECURE",
                ..
            })
        ));
    }

    #[test]
    fn accepts_mock_and_validates_openai_settings() {
        let mock = config_from(&[
            ("DATABASE_URL", "postgres://localhost/learna"),
            ("AI_PROVIDER", "mock"),
        ])
        .expect("mock config");
        assert!(matches!(mock.ai, AiProviderConfig::Mock));

        let incomplete = config_from(&[
            ("DATABASE_URL", "postgres://localhost/learna"),
            ("AI_PROVIDER", "openai"),
        ]);
        assert!(matches!(
            incomplete,
            Err(ConfigError::Missing("AI_BASE_URL"))
        ));

        let configured = config_from(&[
            ("DATABASE_URL", "postgres://localhost/learna"),
            ("AI_PROVIDER", "openai"),
            ("AI_BASE_URL", "https://api.example.test/v1/"),
            ("AI_API_KEY", "test-secret-key"),
            ("AI_MODEL", "test-model"),
        ])
        .expect("openai config");
        match configured.ai {
            AiProviderConfig::OpenAi {
                base_url, model, ..
            } => {
                assert_eq!(base_url, "https://api.example.test/v1");
                assert_eq!(model, "test-model");
            }
            other => panic!("unexpected provider: {other:?}"),
        }
    }

    #[test]
    fn debug_output_redacts_secrets() {
        let config = config_from(&[
            (
                "DATABASE_URL",
                "postgres://user:database-secret@localhost/learna",
            ),
            ("AI_PROVIDER", "openai"),
            ("AI_BASE_URL", "https://api.example.test/v1"),
            ("AI_API_KEY", "api-secret"),
            ("AI_MODEL", "test-model"),
        ])
        .expect("valid config");

        let rendered = format!("{config:?}");
        assert!(!rendered.contains("database-secret"));
        assert!(!rendered.contains("api-secret"));
        assert!(rendered.contains("[redacted]"));
    }
}
