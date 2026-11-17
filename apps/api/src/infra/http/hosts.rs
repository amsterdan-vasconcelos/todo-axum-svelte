use std::{
    net::{Ipv4Addr, Ipv6Addr},
    str::FromStr,
    sync::Arc,
};

use thiserror::Error;
use url::Host;

use authority::Hostname;
pub(crate) use validation::validate;

mod authority;
mod validation;

#[derive(Clone, Debug)]
pub(crate) struct HostsConfig {
    hosts: Arc<[Hostname]>,
}

#[derive(Debug, Error)]
pub(crate) enum HostsConfigError {
    #[error("API_ALLOWED_HOSTS deve conter pelo menos um host")]
    EmptyHosts,

    #[error(
        "host inválido em API_ALLOWED_HOSTS: {0}; use nomes sem esquema, porta, caminho ou curingas"
    )]
    InvalidHost(String),
}

impl Default for HostsConfig {
    fn default() -> Self {
        Self {
            hosts: vec![
                Hostname(Host::Domain("localhost".to_string())),
                Hostname(Host::Ipv4(Ipv4Addr::LOCALHOST)),
                Hostname(Host::Ipv6(Ipv6Addr::LOCALHOST)),
            ]
            .into(),
        }
    }
}

impl FromStr for HostsConfig {
    type Err = HostsConfigError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        if value.trim().is_empty() {
            return Err(HostsConfigError::EmptyHosts);
        }

        let hosts = value
            .split(',')
            .map(|host| {
                let host = host.trim();
                host.parse()
                    .map_err(|_| HostsConfigError::InvalidHost(host.to_string()))
            })
            .collect::<Result<Vec<_>, _>>()?;

        Ok(Self {
            hosts: hosts.into(),
        })
    }
}

#[cfg(test)]
mod tests;
