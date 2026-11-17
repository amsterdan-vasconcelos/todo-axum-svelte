use crate::app::tests::support::{create_list_id, default_page, json_body, request, test_app};
use axum::{Router, http::StatusCode};
use serde_json::{Value, json};

async fn create_task(app: &Router) -> Value {
    let list_id = create_list_id(app).await;
    let body = json!({"list_id": list_id, "name": "Estudar", "description": "Descrição anterior"});
    let response = request(app, "POST", "/tasks", &body.to_string()).await;
    assert_eq!(response.status(), StatusCode::CREATED);
    json_body(response).await
}

async fn check_update(body: Value, expected_description: Value) {
    let app = test_app().await;
    let original = create_task(&app).await;
    let id = original["id"].as_str().expect("a tarefa deveria ter um ID");
    let response = request(&app, "PUT", &format!("/tasks/{id}"), &body.to_string()).await;
    assert_eq!(response.status(), StatusCode::OK);
    let updated = json_body(response).await;
    assert_eq!(updated["id"], original["id"]);
    assert_eq!(updated["list_id"], original["list_id"]);
    assert_eq!(updated["name"], "Revisar Rust");
    assert_eq!(updated.get("description"), Some(&expected_description));

    let list_id = original["list_id"]
        .as_str()
        .expect("a tarefa deveria pertencer a uma lista");
    let response = request(&app, "GET", &format!("/lists/{list_id}/tasks"), "").await;
    assert_eq!(json_body(response).await, default_page(json!([updated])));
}

#[tokio::test]
async fn updates_name_and_description() {
    check_update(
        json!({"name":" Revisar Rust ", "description":"Texto novo"}),
        json!("Texto novo"),
    )
    .await;
}

#[tokio::test]
async fn null_removes_description() {
    check_update(
        json!({"name":"Revisar Rust", "description":null}),
        Value::Null,
    )
    .await;
}

#[tokio::test]
async fn omitted_description_removes_previous_value() {
    check_update(json!({"name":"Revisar Rust"}), Value::Null).await;
}

#[tokio::test]
async fn returns_not_found_for_missing_task() {
    let app = test_app().await;
    let path = format!("/tasks/{}", uuid::Uuid::new_v4());
    let response = request(&app, "PUT", &path, r#"{"name":"Revisar"}"#).await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    assert_eq!(json_body(response).await["code"], "not_found");
}

#[tokio::test]
async fn rejects_invalid_task_id() {
    let app = test_app().await;
    let response = request(&app, "PUT", "/tasks/invalid", r#"{"name":"Revisar"}"#).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    assert_eq!(json_body(response).await["code"], "invalid_request");
}

#[tokio::test]
async fn rejects_empty_name_without_changing_task() {
    let app = test_app().await;
    let original = create_task(&app).await;
    let id = original["id"].as_str().expect("a tarefa deveria ter um ID");
    let response = request(&app, "PUT", &format!("/tasks/{id}"), r#"{"name":"   "}"#).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let list_id = original["list_id"]
        .as_str()
        .expect("a tarefa deveria pertencer a uma lista");
    let response = request(&app, "GET", &format!("/lists/{list_id}/tasks"), "").await;
    assert_eq!(json_body(response).await, default_page(json!([original])));
}

#[tokio::test]
async fn documents_task_update() {
    let app = test_app().await;
    let document = json_body(request(&app, "GET", "/openapi.json", "").await).await;
    assert_eq!(
        document["paths"]["/tasks/{id}"]["put"]["operationId"],
        "updateTask"
    );
}

#[tokio::test]
async fn rejects_misspelled_description_without_changing_task() {
    let app = test_app().await;
    let original = create_task(&app).await;
    let id = original["id"].as_str().expect("a tarefa deveria ter um ID");
    let response = request(
        &app,
        "PUT",
        &format!("/tasks/{id}"),
        r#"{"name":"Revisar","descripton":"Novo texto"}"#,
    )
    .await;

    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(json_body(response).await["code"], "invalid_json");

    let list_id = original["list_id"]
        .as_str()
        .expect("a tarefa deveria pertencer a uma lista");
    let response = request(&app, "GET", &format!("/lists/{list_id}/tasks"), "").await;
    assert_eq!(json_body(response).await, default_page(json!([original])));
}
