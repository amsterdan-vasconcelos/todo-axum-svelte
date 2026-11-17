use crate::app::tests::support::{create_list_id, default_page, json_body, request, test_app};
use axum::{Router, http::StatusCode};
use serde_json::{Value, json};

async fn create_task(app: &Router, list_id: &str, name: &str) -> Value {
    let body = json!({"list_id": list_id, "name": name});
    let response = request(app, "POST", "/tasks", &body.to_string()).await;
    assert_eq!(response.status(), StatusCode::CREATED);
    json_body(response).await
}

#[tokio::test]
async fn returns_tasks_only_from_requested_list() {
    let app = test_app().await;
    let list_id = create_list_id(&app).await;
    let other_id = create_list_id(&app).await;
    let task = create_task(&app, &list_id, "Estudar Rust").await;
    create_task(&app, &other_id, "Outra tarefa").await;

    let path = format!("/lists/{list_id}/tasks");
    let response = request(&app, "GET", &path, "").await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(json_body(response).await, default_page(json!([task])));
}

#[tokio::test]
async fn returns_empty_for_existing_list_without_tasks() {
    let app = test_app().await;
    let list_id = create_list_id(&app).await;
    let path = format!("/lists/{list_id}/tasks");
    let response = request(&app, "GET", &path, "").await;

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(json_body(response).await, default_page(json!([])));
}

#[tokio::test]
async fn returns_not_found_for_missing_list() {
    let app = test_app().await;
    let path = format!("/lists/{}/tasks", uuid::Uuid::new_v4());
    let response = request(&app, "GET", &path, "").await;

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    assert_eq!(json_body(response).await["code"], "not_found");
}

#[tokio::test]
async fn rejects_invalid_list_id() {
    let app = test_app().await;
    let response = request(&app, "GET", "/lists/invalid/tasks", "").await;

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    assert_eq!(json_body(response).await["code"], "invalid_request");
}

#[tokio::test]
async fn documents_task_listing() {
    let app = test_app().await;
    let document = json_body(request(&app, "GET", "/openapi.json", "").await).await;
    let operation = &document["paths"]["/lists/{id}/tasks"]["get"];

    assert_eq!(operation["operationId"], "listTasks");
    assert!(
        operation["responses"]["200"]["content"]["application/json"]["schema"]["$ref"].is_string()
    );
}
