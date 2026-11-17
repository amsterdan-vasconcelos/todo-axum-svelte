use crate::app::tests::support::{default_page, json_body, request, test_app};
use axum::http::StatusCode;
use serde_json::json;
#[tokio::test]
async fn returns_empty_when_no_lists_exist() {
    let app = test_app().await;
    let response = request(&app, "GET", "/lists", "").await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(json_body(response).await, default_page(json!([])));
}

#[tokio::test]
async fn returns_created_list_by_id() {
    let app = test_app().await;
    let response = request(&app, "POST", "/lists", r#"{"name":" Compras "}"#).await;
    assert_eq!(response.status(), StatusCode::CREATED);
    let created = json_body(response).await;
    let id = created["id"]
        .as_str()
        .expect("o ID retornado deveria ser uma string");
    uuid::Uuid::parse_str(id).expect("o ID retornado deveria ser um UUID válido");
    assert_eq!(created["name"], "Compras");
    let path = format!("/lists/{id}");

    let response = request(&app, "GET", &path, "").await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(json_body(response).await, created);
}
