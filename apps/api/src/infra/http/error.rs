use axum::http::StatusCode;

mod rejections;
mod response;
pub(crate) use response::ErrorResponse;

pub enum ApiError {
    Overloaded,
    InvalidHost,
    HostNotAllowed,
    RequestTimeout,
    BadRequest(String),
    InvalidJson { status: StatusCode, message: String },
    InvalidPath { status: StatusCode, message: String },
    NotFound(String),
    MethodNotAllowed,
    ServiceUnavailable(Box<dyn std::error::Error + Send + Sync>),
    Internal(Box<dyn std::error::Error + Send + Sync>),
}

#[cfg(test)]
mod tests;
