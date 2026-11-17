use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode},
    response::Response,
};
use serde_json::json;
use tower::ServiceExt;

use super::support::json_body;

fn host_request(method: &str, uri: &str, hosts: &[&str], body: &str) -> Request<Body> {
    let mut request = Request::builder()
        .method(method)
        .uri(uri)
        .header("content-type", "application/json");
    for host in hosts {
        request = request.header("host", *host);
    }
    request
        .body(Body::from(body.to_string()))
        .expect("a requisição deveria ser válida")
}

async fn send(app: &Router, request: Request<Body>) -> Response {
    app.clone()
        .oneshot(request)
        .await
        .expect("o roteador deveria responder")
}

async fn assert_rejected(response: Response, status: StatusCode) {
    assert_eq!(response.status(), status);
    let expected = if status == StatusCode::FORBIDDEN {
        json!({"code": "host_not_allowed", "message": "host não permitido"})
    } else {
        json!({"code": "invalid_host", "message": "host da requisição inválido"})
    };
    assert_eq!(json_body(response).await, expected);
}

mod authorities;
mod configuration;
mod mutations;
mod requests;
mod schemas;
