use std::str::FromStr;

use axum::http::{HeaderValue, Method, header::CONTENT_TYPE};
use thiserror::Error;
use tower_http::cors::CorsLayer;
use url::Url;

#[derive(Debug)]
pub(crate) struct CorsConfig {
    origins: Vec<HeaderValue>,
}

#[derive(Debug, Error)]
pub(crate) enum CorsConfigError {
    #[error("CORS_ALLOWED_ORIGINS deve conter pelo menos uma origem")]
    EmptyOrigins,

    #[error("origem CORS inválida: {0}; use http(s)://host[:porta], sem caminho ou barra final")]
    InvalidOrigin(String),
}

impl CorsConfig {
    pub(crate) fn into_layer(self) -> CorsLayer {
        CorsLayer::new()
            .allow_origin(self.origins)
            .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE])
            .allow_headers([CONTENT_TYPE])
    }
}

impl Default for CorsConfig {
    fn default() -> Self {
        Self {
            origins: vec![
                HeaderValue::from_static("http://localhost:5173"),
                HeaderValue::from_static("http://127.0.0.1:5173"),
            ],
        }
    }
}

impl FromStr for CorsConfig {
    type Err = CorsConfigError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        if value.trim().is_empty() {
            return Err(CorsConfigError::EmptyOrigins);
        }

        let origins = value
            .split(',')
            .map(|origin| parse_origin(origin.trim()))
            .collect::<Result<Vec<_>, _>>()?;

        Ok(Self { origins })
    }
}

fn parse_origin(value: &str) -> Result<HeaderValue, CorsConfigError> {
    let invalid = || CorsConfigError::InvalidOrigin(value.to_string());
    let (_, authority) = value.split_once("://").ok_or_else(invalid)?;

    // Verifica a forma original antes de o parser normalizar caminhos e caracteres.
    if authority.contains(['/', '\\', '?', '#', '@'])
        || authority.ends_with(':')
        || value
            .chars()
            .any(|character| character.is_whitespace() || character.is_control())
    {
        return Err(invalid());
    }

    let url = Url::parse(value).map_err(|_| invalid())?;
    if !matches!(url.scheme(), "http" | "https") || !url.has_host() {
        return Err(invalid());
    }

    HeaderValue::from_str(&url.origin().ascii_serialization()).map_err(|_| invalid())
}

#[cfg(test)]
mod tests;
