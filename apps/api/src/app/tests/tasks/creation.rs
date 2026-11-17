use crate::app::tests::support::{create_list_id, json_body, request, test_app};
use axum::http::StatusCode;
use serde_json::json;
async fn check_task_creation(description: Option<&str>) {
    let app = test_app().await;
    let list_id = create_list_id(&app).await;
    let mut body = json!({"list_id": list_id, "name": "  Estudar Rust  "});
    if let Some(description) = description {
        body["description"] = json!(description);
    }
    let response = request(&app, "POST", "/tasks", &body.to_string()).await;
    assert_eq!(response.status(), StatusCode::CREATED);
    let created = json_body(response).await;
    assert_eq!(created["list_id"], list_id);
    assert_eq!(created["name"], "Estudar Rust");
    assert_eq!(created.get("description"), Some(&json!(description)));
    created["id"]
        .as_str()
        .expect("a tarefa deveria ter um ID textual")
        .parse::<uuid::Uuid>()
        .expect("o ID da tarefa deveria ser um UUID válido");
}

#[tokio::test]
async fn creates_task_with_description() {
    check_task_creation(Some("Ler sobre ownership")).await;
}

#[tokio::test]
async fn creates_task_without_description() {
    check_task_creation(None).await;
}

#[tokio::test]
async fn rejects_missing_list() {
    let app = test_app().await;
    let body = json!({"list_id": uuid::Uuid::new_v4().to_string(), "name": "Estudar"});
    let response = request(&app, "POST", "/tasks", &body.to_string()).await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    assert_eq!(json_body(response).await["code"], "not_found");
}

#[tokio::test]
async fn rejects_deleted_list() {
    let app = test_app().await;
    let list_id = create_list_id(&app).await;
    let response = request(&app, "DELETE", &format!("/lists/{list_id}"), "").await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    let body = json!({"list_id": list_id, "name": "Estudar"});
    let response = request(&app, "POST", "/tasks", &body.to_string()).await;

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    let error = json_body(response).await;
    assert_eq!(error["code"], "not_found");
    assert_eq!(error["message"], "lista não encontrada");
}

#[tokio::test]
async fn rejects_invalid_list_id() {
    let app = test_app().await;
    let response = request(
        &app,
        "POST",
        "/tasks",
        r#"{"list_id":"invalid","name":"Estudar"}"#,
    )
    .await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    assert_eq!(json_body(response).await["code"], "invalid_request");
}

#[tokio::test]
async fn rejects_empty_name() {
    let app = test_app().await;
    let list_id = create_list_id(&app).await;
    let body = json!({"list_id": list_id, "name": "   "});
    let response = request(&app, "POST", "/tasks", &body.to_string()).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    assert_eq!(json_body(response).await["code"], "invalid_request");
}
