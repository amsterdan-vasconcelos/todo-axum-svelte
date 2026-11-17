use crate::app::build_app;
use crate::app::tests::support::{json_body, request, test_app};
use crate::config::http::HttpConfig;
use crate::infra::turso::database::open_database;
use crate::{
    features::{
        list::app::interfaces::list_repository::ListRepositoryError,
        task::app::interfaces::task_repository::TaskRepositoryError,
    },
    infra::{http::error::ApiError, turso::database::connect},
};
use axum::response::IntoResponse;
use axum::{http::StatusCode, response::Response};
use serde_json::{Value, json};
use turso::transaction::TransactionBehavior;

async fn assert_unavailable(response: Response) {
    assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(
        json_body(response).await,
        json!({
            "code": "service_unavailable",
            "message": "banco temporariamente ocupado; tente novamente"
        })
    );
}

async fn check_busy_write(path: &str, body: Value) {
    let database = open_database(":memory:")
        .await
        .expect("o banco deveria abrir");
    let app = build_app(database.clone(), HttpConfig::default());
    let mut connection = connect(database.raw())
        .await
        .expect("a conexão deveria abrir");
    let fallback_id = uuid::Uuid::new_v4().to_string();
    let list_id = body["list_id"].as_str().unwrap_or(&fallback_id);
    connection
        .execute(
            "INSERT INTO lists (id, name) VALUES (?1, 'Escola')",
            [list_id],
        )
        .await
        .expect("a lista inicial deveria ser criada");
    let transaction = connection
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .await
        .expect("a transação deveria obter o bloqueio de escrita");

    assert_unavailable(request(&app, "POST", path, &body.to_string()).await).await;

    transaction
        .rollback()
        .await
        .expect("a transação de teste deveria ser desfeita");
    let response = request(&app, "POST", path, &body.to_string()).await;
    assert_eq!(response.status(), StatusCode::CREATED);
}

#[tokio::test]
async fn busy_list_write_returns_503_and_recovers_after_lock_release() {
    check_busy_write("/lists", json!({"name": "Compras"})).await;
}

#[tokio::test]
async fn busy_task_write_returns_503_and_recovers_after_lock_release() {
    check_busy_write(
        "/tasks",
        json!({"list_id": uuid::Uuid::new_v4().to_string(), "name": "Estudar"}),
    )
    .await;
}

#[tokio::test]
async fn busy_and_busy_snapshot_return_503_without_exposing_database_details() {
    for cause in [turso::Error::Busy, turso::Error::BusySnapshot] {
        let list_error = ListRepositoryError::from(cause("detalhe interno".into()));
        assert!(matches!(&list_error, ListRepositoryError::Busy(_)));
        assert_unavailable(ApiError::from(list_error).into_response()).await;

        let task_error = TaskRepositoryError::from(cause("detalhe interno".into()));
        assert!(matches!(&task_error, TaskRepositoryError::Busy(_)));
        assert_unavailable(ApiError::from(task_error).into_response()).await;
    }
}

#[tokio::test]
async fn all_database_operations_document_503() {
    let app = test_app().await;
    let document = json_body(request(&app, "GET", "/openapi.json", "").await).await;

    for (path, methods) in [
        ("/lists", &["get", "post"][..]),
        ("/lists/{id}", &["get", "put", "delete"][..]),
        ("/tasks", &["post"][..]),
        ("/tasks/{id}", &["put", "delete"][..]),
        ("/lists/{id}/tasks", &["get"][..]),
    ] {
        for method in methods {
            assert_eq!(
                document["paths"][path][method]["responses"]["503"]["content"]["application/json"]
                    ["schema"]["$ref"],
                "#/components/schemas/ErrorResponse",
                "{method} {path} deveria documentar a resposta 503"
            );
        }
    }
}

#[tokio::test]
async fn exhausted_pool_returns_503_and_recovers_when_a_connection_is_returned() {
    let pool = open_database(":memory:")
        .await
        .expect("o banco deveria abrir");
    let app = build_app(pool.clone(), HttpConfig::default());
    let mut loans = Vec::new();
    for _ in 0..crate::config::database::POOL_SIZE {
        loans.push(pool.get().await.expect("deveria haver vaga"));
    }

    assert_unavailable(request(&app, "GET", "/lists", "").await).await;
    drop(loans.pop());
    let response = request(&app, "GET", "/lists", "").await;
    assert_eq!(response.status(), StatusCode::OK);
}
