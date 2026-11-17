use super::ApiError;
use crate::config::http::BODY_TIMEOUT;
use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;

#[derive(Serialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub(crate) enum ErrorCode {
    Overloaded,
    InvalidHost,
    HostNotAllowed,
    RequestTimeout,
    InvalidRequest,
    InvalidJson,
    InvalidPath,
    NotFound,
    MethodNotAllowed,
    ServiceUnavailable,
    InternalError,
}

#[derive(Serialize, utoipa::ToSchema)]
pub(crate) struct ErrorResponse {
    code: ErrorCode,
    message: String,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, code, message) = match self {
            Self::Overloaded => (
                StatusCode::SERVICE_UNAVAILABLE,
                ErrorCode::Overloaded,
                "API ocupada; tente novamente".to_string(),
            ),
            Self::InvalidHost => (
                StatusCode::BAD_REQUEST,
                ErrorCode::InvalidHost,
                "host da requisição inválido".to_string(),
            ),
            Self::HostNotAllowed => (
                StatusCode::FORBIDDEN,
                ErrorCode::HostNotAllowed,
                "host não permitido".to_string(),
            ),
            Self::RequestTimeout => (
                StatusCode::REQUEST_TIMEOUT,
                ErrorCode::RequestTimeout,
                format!(
                    "o corpo da requisição deve ser recebido em até {} segundos",
                    BODY_TIMEOUT.as_secs()
                ),
            ),
            Self::BadRequest(message) => {
                (StatusCode::BAD_REQUEST, ErrorCode::InvalidRequest, message)
            }
            Self::NotFound(message) => (StatusCode::NOT_FOUND, ErrorCode::NotFound, message),
            Self::MethodNotAllowed => (
                StatusCode::METHOD_NOT_ALLOWED,
                ErrorCode::MethodNotAllowed,
                "método não permitido".to_string(),
            ),
            Self::ServiceUnavailable(error) => {
                tracing::warn!(error = ?error, "banco temporariamente ocupado");
                (
                    StatusCode::SERVICE_UNAVAILABLE,
                    ErrorCode::ServiceUnavailable,
                    "banco temporariamente ocupado; tente novamente".to_string(),
                )
            }
            Self::Internal(error) => {
                tracing::error!(error = ?error, "erro interno ao atender requisição");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    ErrorCode::InternalError,
                    "erro interno do servidor".to_string(),
                )
            }
            Self::InvalidJson { status, message } => (status, ErrorCode::InvalidJson, message),
            Self::InvalidPath { status, message } => (status, ErrorCode::InvalidPath, message),
        };

        (status, Json(ErrorResponse { code, message })).into_response()
    }
}
