use axum::{
    extract::{Request, State},
    http::{HeaderMap, Uri, Version, header::HOST},
    middleware::Next,
    response::Response,
};

use super::{HostsConfig, authority::RequestAuthority};
use crate::infra::http::error::ApiError;

pub(crate) async fn validate(
    State(config): State<HostsConfig>,
    request: Request,
    next: Next,
) -> Result<Response, ApiError> {
    let authority = request_authority(&request)?;
    if !config.hosts.contains(&authority.hostname) {
        return Err(ApiError::HostNotAllowed);
    }

    Ok(next.run(request).await)
}

fn request_authority(request: &Request) -> Result<RequestAuthority, ApiError> {
    let host = host_header(request.headers())?;
    let uri = uri_authority(request.uri())?;
    resolve_authority(host, uri, request.version(), request.uri().scheme_str())
}

fn host_header(headers: &HeaderMap) -> Result<Option<RequestAuthority>, ApiError> {
    let mut values = headers.get_all(HOST).iter();
    let Some(value) = values.next() else {
        return Ok(None);
    };
    if values.next().is_some() {
        return Err(ApiError::InvalidHost);
    }
    let value = value.to_str().map_err(|_| ApiError::InvalidHost)?;
    Ok(Some(parse_authority(value)?))
}

fn uri_authority(uri: &Uri) -> Result<Option<RequestAuthority>, ApiError> {
    let Some(authority) = uri.authority() else {
        return Ok(None);
    };
    Ok(Some(parse_authority(authority.as_str())?))
}

fn parse_authority(value: &str) -> Result<RequestAuthority, ApiError> {
    value.parse().map_err(|_| ApiError::InvalidHost)
}

fn resolve_authority(
    host: Option<RequestAuthority>,
    uri: Option<RequestAuthority>,
    version: Version,
    scheme: Option<&str>,
) -> Result<RequestAuthority, ApiError> {
    match (host, uri) {
        (Some(host), Some(uri)) if host.matches(&uri, scheme) => Ok(uri),
        (Some(_), Some(_)) => Err(ApiError::InvalidHost),
        (Some(host), None) => Ok(host),
        // HTTP/2 e HTTP/3 transportam :authority na URI, sem exigir Host.
        (None, Some(uri)) if matches!(version, Version::HTTP_2 | Version::HTTP_3) => Ok(uri),
        _ => Err(ApiError::InvalidHost),
    }
}
