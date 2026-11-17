use super::ConfigError;
use crate::infra::http::{cors::CorsConfig, hosts::HostsConfig};
use std::time::Duration;

pub(crate) const MAX_REQUESTS: usize = 32;
pub(crate) const BODY_SIZE_LIMIT: usize = 64 * 1024;
pub(crate) const BODY_TIMEOUT: Duration = Duration::from_secs(10);

#[derive(Debug, Default)]
pub(crate) struct HttpConfig {
    pub(crate) cors: CorsConfig,
    pub(crate) hosts: HostsConfig,
}

impl HttpConfig {
    pub(super) fn from_values(
        origins: Option<String>,
        hosts: Option<String>,
    ) -> Result<Self, ConfigError> {
        let cors = match origins {
            Some(value) => value.parse()?,
            None => CorsConfig::default(),
        };
        let hosts = match hosts {
            Some(value) => value.parse()?,
            None => HostsConfig::default(),
        };
        Ok(Self { cors, hosts })
    }
}
