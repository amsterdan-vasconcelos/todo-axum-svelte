use crate::app::tests::support::{default_page, json_body, request, test_app};
use axum::http::StatusCode;
use serde_json::json;
#[tokio::test]
async fn updates_list_and_exposes_updated_name_in_listing() {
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

    let response = request(&app, "PUT", &path, r#"{"name":"Escola"}"#).await;
    assert_eq!(response.status(), StatusCode::OK);
    let updated = json_body(response).await;
    assert_eq!(updated, json!({"id": id, "name": "Escola"}));
    assert_eq!(
        json_body(request(&app, "GET", "/lists", "").await).await,
        default_page(json!([updated]))
    );
}
