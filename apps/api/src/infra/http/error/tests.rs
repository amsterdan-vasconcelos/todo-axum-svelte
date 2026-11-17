use super::*;
use axum::{body::to_bytes, http::StatusCode, response::IntoResponse};
#[tokio::test]
async fn internal_error_does_not_expose_its_cause_in_response() {
    let cause = std::io::Error::other("detalhe interno do banco");
    let response = ApiError::Internal(Box::new(cause)).into_response();

    assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
    let body = to_bytes(response.into_body(), 1024)
        .await
        .expect("o corpo da resposta de erro deveria ser legível");
    assert_eq!(
        body.as_ref(),
        br#"{"code":"internal_error","message":"erro interno do servidor"}"#
    );
}
