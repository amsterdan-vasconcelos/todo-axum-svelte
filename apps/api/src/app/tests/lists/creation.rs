use crate::app::tests::support::{default_page, json_body, request, test_app};
use axum::http::StatusCode;
use serde_json::json;
#[tokio::test]
async fn creates_list_with_trimmed_name_and_uuid() {
    let app = test_app().await;
    let response = request(&app, "POST", "/lists", r#"{"name":" Compras "}"#).await;
    assert_eq!(response.status(), StatusCode::CREATED);
    let created = json_body(response).await;
    let id = created["id"]
        .as_str()
        .expect("o ID retornado deveria ser uma string");
    uuid::Uuid::parse_str(id).expect("o ID retornado deveria ser um UUID válido");
    assert_eq!(created["name"], "Compras");
}

#[tokio::test]
async fn invalid_requests_return_json_errors_without_creating_lists() {
    let app = test_app().await;
    for body in [r#"{"name":"   "}"#, r#"{"name":"#] {
        let response = request(&app, "POST", "/lists", body).await;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        assert!(json_body(response).await["message"].is_string());
    }
    let response = request(&app, "GET", "/lists/invalid", "").await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    assert!(json_body(response).await["message"].is_string());
    assert_eq!(
        json_body(request(&app, "GET", "/lists", "").await).await,
        default_page(json!([]))
    );
}
