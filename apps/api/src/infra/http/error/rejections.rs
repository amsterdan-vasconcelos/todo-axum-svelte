use super::ApiError;
use axum::extract::rejection::{JsonRejection, PathRejection};

impl From<JsonRejection> for ApiError {
    fn from(error: JsonRejection) -> Self {
        if is_body_timeout(&error) {
            return Self::RequestTimeout;
        }

        Self::InvalidJson {
            status: error.status(),
            message: error.body_text(),
        }
    }
}

impl From<PathRejection> for ApiError {
    fn from(error: PathRejection) -> Self {
        Self::InvalidPath {
            status: error.status(),
            message: error.body_text(),
        }
    }
}

// O extractor JSON pode encapsular o timeout em outras camadas de erro.
fn is_body_timeout(error: &(dyn std::error::Error + 'static)) -> bool {
    let mut cause = Some(error);
    while let Some(source) = cause {
        if source.is::<tower_http::timeout::TimeoutError>() {
            return true;
        }
        cause = source.source();
    }
    false
}
