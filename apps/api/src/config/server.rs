use super::ConfigError;
use std::{net::SocketAddr, time::Duration};
pub(crate) const MAX_CONNECTIONS: usize = 64;
pub(crate) const HEADER_READ_TIMEOUT: Duration = Duration::from_secs(10);
pub(crate) const SHUTDOWN_TIMEOUT: Duration = Duration::from_secs(15);

#[derive(Debug)]
pub(crate) struct ServerConfig {
    pub(crate) bind_address: SocketAddr,
}

impl ServerConfig {
    pub(super) fn from_value(value: Option<String>) -> Result<Self, ConfigError> {
        let bind_address = value
            .as_deref()
            .unwrap_or("127.0.0.1:8000")
            .parse()
            .map_err(ConfigError::InvalidBindAddress)?;
        Ok(Self { bind_address })
    }
}
