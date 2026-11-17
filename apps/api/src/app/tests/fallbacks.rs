use crate::app::tests::support::{json_body, request, test_app};
use axum::http::StatusCode;
use axum::http::header::ALLOW;
use serde_json::json;
use std::collections::BTreeSet;

#[tokio::test]
async fn unknown_routes_return_json_404_for_different_methods() {
    let app = test_app().await;

    for method in ["GET", "POST", "PATCH"] {
        let response = request(&app, method, "/rota-inexistente", "").await;

        assert_eq!(response.status(), StatusCode::NOT_FOUND);
        assert!(!response.headers().contains_key(ALLOW));
        assert_eq!(
            json_body(response).await,
            json!({"code": "not_found", "message": "rota não encontrada"})
        );
    }
}

#[tokio::test]
async fn unsupported_methods_return_json_405_and_preserve_allowed_methods() {
    let app = test_app().await;

    for (path, expected_methods) in [
        ("/lists", &["GET", "HEAD", "POST"][..]),
        ("/lists/invalid-id", &["DELETE", "GET", "HEAD", "PUT"][..]),
        ("/tasks", &["POST"][..]),
        ("/tasks/invalid-id", &["DELETE", "PUT"][..]),
        ("/lists/invalid-id/tasks", &["GET", "HEAD"][..]),
        ("/health", &["GET", "HEAD"][..]),
        ("/openapi.json", &["GET", "HEAD"][..]),
    ] {
        let response = request(&app, "PATCH", path, "").await;

        assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED, "{path}");
        let allowed: BTreeSet<_> = response.headers()[ALLOW]
            .to_str()
            .expect("Allow deveria conter métodos legíveis")
            .split(',')
            .map(str::trim)
            .collect();
        assert_eq!(
            allowed,
            expected_methods.iter().copied().collect(),
            "{path}"
        );
        assert_eq!(
            json_body(response).await,
            json!({"code": "method_not_allowed", "message": "método não permitido"})
        );
    }
}

#[tokio::test]
async fn missing_resource_keeps_its_specific_not_found_message() {
    let app = test_app().await;
    let id = uuid::Uuid::new_v4();

    for (method, path, message) in [
        ("GET", format!("/lists/{id}"), "lista não encontrada"),
        ("DELETE", format!("/tasks/{id}"), "tarefa não encontrada"),
    ] {
        let response = request(&app, method, &path, "").await;

        assert_eq!(response.status(), StatusCode::NOT_FOUND);
        assert_eq!(
            json_body(response).await,
            json!({"code": "not_found", "message": message})
        );
    }
}
