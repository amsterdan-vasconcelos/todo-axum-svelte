//! Ponto de entrada da configuração, carregada antes do runtime.
use environment::Environment;
pub(crate) use error::ConfigError;
pub(crate) mod database;
pub(crate) mod dotenv;
mod environment;
mod error;
pub(crate) mod http;
pub(crate) mod logging;
pub(crate) mod server;

use database::DatabaseConfig;
use http::HttpConfig;
use logging::LoggingConfig;
use server::ServerConfig;

#[derive(Debug)]
pub(crate) struct AppConfig {
    pub(crate) server: ServerConfig,
    pub(crate) database: DatabaseConfig,
    pub(crate) http: HttpConfig,
    pub(crate) logging: LoggingConfig,
}

impl AppConfig {
    pub(crate) fn from_env() -> Result<Self, ConfigError> {
        Self::from_values(Environment::read()?)
    }
    fn from_values(values: Environment) -> Result<Self, ConfigError> {
        Ok(Self {
            server: ServerConfig::from_value(values.bind_address)?,
            database: DatabaseConfig::from_value(values.database_path)?,
            http: HttpConfig::from_values(values.cors_origins, values.allowed_hosts)?,
            logging: LoggingConfig::from_value(values.log_filter)?,
        })
    }
}

#[cfg(test)]
mod tests;
