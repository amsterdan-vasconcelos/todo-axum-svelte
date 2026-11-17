use crate::app::tests::support::{default_page, json_body, request, test_app};
use axum::{Router, http::StatusCode};
use serde_json::{Value, json};

async fn create_list(app: &Router) -> Value {
    let response = request(app, "POST", "/lists", r#"{"name":"Escola"}"#).await;
    assert_eq!(response.status(), StatusCode::CREATED);
    json_body(response).await
}

#[tokio::test]
async fn rejects_unknown_fields_when_creating_list() {
    let app = test_app().await;
    let response = request(&app, "POST", "/lists", r#"{"name":"Escola","extra":true}"#).await;
    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(json_body(response).await["code"], "invalid_json");
    assert_eq!(
        json_body(request(&app, "GET", "/lists", "").await).await,
        default_page(json!([]))
    );
}

#[tokio::test]
async fn rejects_unknown_fields_without_updating_list() {
    let app = test_app().await;
    let original = create_list(&app).await;
    let id = original["id"].as_str().expect("a lista deveria ter um ID");
    let path = format!("/lists/{id}");
    let response = request(&app, "PUT", &path, r#"{"name":"Compras","extra":true}"#).await;
    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        json_body(request(&app, "GET", &path, "").await).await,
        original
    );
}

#[tokio::test]
async fn rejects_unknown_fields_without_creating_task() {
    let app = test_app().await;
    let list = create_list(&app).await;
    let body = json!({"list_id":list["id"], "name":"Estudar", "descripton":"Texto"});
    let response = request(&app, "POST", "/tasks", &body.to_string()).await;
    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);

    let id = list["id"].as_str().expect("a lista deveria ter um ID");
    let response = request(&app, "GET", &format!("/lists/{id}/tasks"), "").await;
    assert_eq!(json_body(response).await, default_page(json!([])));
}

#[tokio::test]
async fn openapi_disallows_unknown_request_fields() {
    let app = test_app().await;
    let document = json_body(request(&app, "GET", "/openapi.json", "").await).await;

    for name in [
        "CreateListRequest",
        "UpdateListRequest",
        "CreateTaskRequest",
        "UpdateTaskRequest",
    ] {
        assert_eq!(
            document["components"]["schemas"][name]["additionalProperties"], false,
            "{name}"
        );
    }
}
