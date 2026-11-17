use crate::config::http::HttpConfig;
use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode},
    response::Response,
};
use serde_json::{Value, json};
use tower::ServiceExt;

use crate::app::build_app;
use crate::infra::turso::database::open_database;

pub(super) async fn test_app() -> Router {
    build_app(
        open_database(":memory:")
            .await
            .expect("o banco em memória deveria ser inicializado"),
        HttpConfig::default(),
    )
}

pub(super) async fn request(app: &Router, method: &str, path: &str, body: &str) -> Response {
    let request = Request::builder()
        .method(method)
        .uri(path)
        .header("host", "localhost")
        .header("content-type", "application/json")
        .body(Body::from(body.to_owned()))
        .expect("a requisição HTTP de teste deveria ser construída");

    app.clone()
        .oneshot(request)
        .await
        .expect("o roteador deveria processar a requisição")
}

pub(super) async fn json_body(response: Response) -> Value {
    assert_eq!(response.headers()["content-type"], "application/json");
    let bytes = to_bytes(response.into_body(), 1024 * 1024)
        .await
        .expect("o corpo da resposta deveria ser legível");
    serde_json::from_slice(&bytes).expect("a resposta deveria conter JSON válido")
}

pub(super) fn default_page(items: Value) -> Value {
    json!({"items": items, "pagination": {"limit": 50, "offset": 0, "has_more": false}})
}

pub(super) async fn create_list_id(app: &Router) -> String {
    let response = request(app, "POST", "/lists", r#"{"name":"Escola"}"#).await;
    assert_eq!(response.status(), StatusCode::CREATED);
    json_body(response).await["id"]
        .as_str()
        .expect("a lista criada deveria ter um ID textual")
        .to_string()
}
