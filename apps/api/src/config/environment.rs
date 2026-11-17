use super::ConfigError;
use std::env;

#[derive(Default)]
pub(super) struct Environment {
    pub(super) bind_address: Option<String>,
    pub(super) database_path: Option<String>,
    pub(super) cors_origins: Option<String>,
    pub(super) allowed_hosts: Option<String>,
    pub(super) log_filter: Option<String>,
}

impl Environment {
    pub(super) fn read() -> Result<Self, ConfigError> {
        Ok(Self {
            bind_address: optional("API_BIND_ADDRESS")?,
            database_path: optional("DATABASE_PATH")?,
            cors_origins: optional("CORS_ALLOWED_ORIGINS")?,
            allowed_hosts: optional("API_ALLOWED_HOSTS")?,
            log_filter: optional("RUST_LOG")?,
        })
    }
}

fn optional(variable: &'static str) -> Result<Option<String>, ConfigError> {
    match env::var(variable) {
        Ok(value) => Ok(Some(value)),
        Err(env::VarError::NotPresent) => Ok(None),
        Err(source) => Err(ConfigError::Environment { variable, source }),
    }
}
