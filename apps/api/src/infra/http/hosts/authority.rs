use std::str::FromStr;

use axum::http::uri::Authority;
use thiserror::Error;
use url::Host;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Hostname(pub(super) Host<String>);

#[derive(Debug, Error)]
#[error("host inválido")]
pub(super) struct InvalidHost;

impl FromStr for Hostname {
    type Err = InvalidHost;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let authority = value.parse::<Authority>().map_err(|_| InvalidHost)?;
        if authority.host() != value || value.contains(['*', '%', ',']) {
            return Err(InvalidHost);
        }

        let mut host = Host::parse(value).map_err(|_| InvalidHost)?;
        if let Host::Domain(domain) = &mut host {
            // Um ponto final representa o mesmo nome DNS absoluto.
            if domain.ends_with('.') {
                domain.pop();
            }
            if domain.is_empty() || domain.ends_with('.') {
                return Err(InvalidHost);
            }
        }
        Ok(Self(host))
    }
}

pub(super) struct RequestAuthority {
    pub(super) hostname: Hostname,
    port: Option<u16>,
}

impl FromStr for RequestAuthority {
    type Err = InvalidHost;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let authority = value.parse::<Authority>().map_err(|_| InvalidHost)?;
        let hostname = authority.host().parse()?;
        // Authority aceita userinfo e não garante que uma porta informada seja válida.
        let suffix = value.strip_prefix(authority.host()).ok_or(InvalidHost)?;
        let port = if suffix.is_empty() {
            None
        } else {
            let port = suffix.strip_prefix(':').ok_or(InvalidHost)?;
            if port.is_empty() || !port.bytes().all(|byte| byte.is_ascii_digit()) {
                return Err(InvalidHost);
            }
            Some(port.parse().map_err(|_| InvalidHost)?)
        };
        Ok(Self { hostname, port })
    }
}

impl RequestAuthority {
    pub(super) fn matches(&self, other: &Self, scheme: Option<&str>) -> bool {
        let default_port = match scheme {
            Some("http") => Some(80),
            Some("https") => Some(443),
            _ => None,
        };
        self.hostname == other.hostname && self.port.or(default_port) == other.port.or(default_port)
    }
}
