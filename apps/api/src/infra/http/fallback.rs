use super::error::ApiError;

pub(crate) async fn not_found() -> ApiError {
    ApiError::NotFound("rota não encontrada".to_string())
}

pub(crate) async fn method_not_allowed() -> ApiError {
    ApiError::MethodNotAllowed
}
