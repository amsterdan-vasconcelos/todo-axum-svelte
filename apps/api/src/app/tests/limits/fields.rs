use super::seeded_app;
use crate::app::tests::support::{default_page, json_body, request};
use axum::http::StatusCode;
use serde_json::json;

#[tokio::test]
async fn oversized_fields_are_rejected_without_changing_data() {
    let (app, list, task) = seeded_app().await;
    let list_id = list["id"].as_str().expect("a lista deveria ter um ID");
    let task_id = task["id"].as_str().expect("a tarefa deveria ter um ID");
    let list_path = format!("/lists/{list_id}");
    let task_path = format!("/tasks/{task_id}");

    for (method, path, body, limit) in [
        ("POST", "/lists", json!({"name": "á".repeat(101)}), "100"),
        ("PUT", &list_path, json!({"name": "á".repeat(101)}), "100"),
        (
            "POST",
            "/tasks",
            json!({"list_id": list_id, "name": "á".repeat(201)}),
            "200",
        ),
        ("PUT", &task_path, json!({"name": "á".repeat(201)}), "200"),
        (
            "POST",
            "/tasks",
            json!({"list_id": list_id, "name": "Estudar", "description": "á".repeat(5001)}),
            "5000",
        ),
        (
            "PUT",
            &task_path,
            json!({"name": "Alterado", "description": "á".repeat(5001)}),
            "5000",
        ),
    ] {
        let response = request(&app, method, path, &body.to_string()).await;
        assert_eq!(
            response.status(),
            StatusCode::BAD_REQUEST,
            "{method} {path}"
        );
        let error = json_body(response).await;
        assert_eq!(error["code"], "invalid_request");
        assert!(
            error["message"]
                .as_str()
                .expect("a mensagem deveria ser texto")
                .contains(limit)
        );
    }

    assert_eq!(
        json_body(request(&app, "GET", "/lists", "").await).await,
        default_page(json!([list]))
    );
    let path = format!("/lists/{list_id}/tasks");
    assert_eq!(
        json_body(request(&app, "GET", &path, "").await).await,
        default_page(json!([task]))
    );
}

#[tokio::test]
async fn accepts_unicode_fields_at_limits() {
    let (app, list, _) = seeded_app().await;
    let body = json!({"name": "á".repeat(100)});
    assert_eq!(
        request(&app, "POST", "/lists", &body.to_string())
            .await
            .status(),
        StatusCode::CREATED
    );

    let body =
        json!({"list_id": list["id"], "name": "á".repeat(200), "description": "🦀".repeat(5000)});
    let response = request(&app, "POST", "/tasks", &body.to_string()).await;
    assert_eq!(response.status(), StatusCode::CREATED);
    let task = json_body(response).await;
    assert_eq!(task["name"], body["name"]);
    assert_eq!(task["description"], body["description"]);
}
