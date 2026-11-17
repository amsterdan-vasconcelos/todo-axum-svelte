use crate::app::tests::support::{json_body, request, test_app};
use axum::{Router, http::StatusCode};
use serde_json::{Value, json};

pub(super) async fn seeded_app() -> (Router, Value, Value) {
    let app = test_app().await;
    let response = request(&app, "POST", "/lists", r#"{"name":"Escola"}"#).await;
    assert_eq!(response.status(), StatusCode::CREATED);
    let list = json_body(response).await;
    let body = json!({"list_id": list["id"], "name": "Estudar", "description": "Texto anterior"});
    let response = request(&app, "POST", "/tasks", &body.to_string()).await;
    assert_eq!(response.status(), StatusCode::CREATED);
    let task = json_body(response).await;
    (app, list, task)
}

mod body;
mod fields;
mod schemas;
