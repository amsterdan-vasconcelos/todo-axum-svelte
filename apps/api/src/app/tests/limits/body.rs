use super::seeded_app;
use crate::app::tests::support::{json_body, request};
use axum::http::StatusCode;
use serde_json::json;

#[tokio::test]
async fn json_body_limit_is_64_kib_for_create_and_update_routes() {
    let (app, list, task) = seeded_app().await;
    let list_path = format!(
        "/lists/{}",
        list["id"].as_str().expect("a lista deveria ter ID")
    );
    let task_path = format!(
        "/tasks/{}",
        task["id"].as_str().expect("a tarefa deveria ter ID")
    );

    for (method, path, body, status) in [
        (
            "POST",
            "/lists",
            json!({"name": "Compras"}),
            StatusCode::CREATED,
        ),
        (
            "PUT",
            &list_path,
            json!({"name": "Compras"}),
            StatusCode::OK,
        ),
        (
            "POST",
            "/tasks",
            json!({"list_id": list["id"], "name": "Revisar"}),
            StatusCode::CREATED,
        ),
        (
            "PUT",
            &task_path,
            json!({"name": "Revisar"}),
            StatusCode::OK,
        ),
    ] {
        let mut body = body.to_string();
        body.push_str(&" ".repeat(64 * 1024 - body.len()));

        let response = request(&app, method, path, &format!("{body} ")).await;
        assert_eq!(
            response.status(),
            StatusCode::PAYLOAD_TOO_LARGE,
            "{method} {path}"
        );
        let error = json_body(response).await;
        assert_eq!(error["code"], "invalid_json");
        assert!(error["message"].is_string());

        assert_eq!(
            request(&app, method, path, &body).await.status(),
            status,
            "{method} {path}"
        );
    }
}
