use super::*;
use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use tower::ServiceExt;

#[tokio::test]
async fn configured_http_values_reach_the_application() {
    let config = AppConfig::from_values(Environment {
        bind_address: Some("127.0.0.1:8100".into()),
        database_path: Some(":memory:".into()),
        cors_origins: Some("https://frontend.example".into()),
        allowed_hosts: Some("api.example".into()),
        log_filter: Some("warn".into()),
    })
    .expect("a configuração deveria ser válida");
    assert_eq!(config.server.bind_address.port(), 8100);
    assert_eq!(config.database.path, ":memory:");
    assert_eq!(config.logging.filter.to_string(), "warn");
    let database = crate::infra::turso::database::open_database(&config.database.path)
        .await
        .expect("o banco deveria abrir");
    let app = crate::app::build_app(database, config.http);
    for (host, expected) in [
        ("api.example", StatusCode::OK),
        ("localhost", StatusCode::FORBIDDEN),
    ] {
        let request = Request::builder()
            .uri("/health")
            .header("host", host)
            .header("origin", "https://frontend.example")
            .body(Body::empty())
            .expect("a requisição deveria ser válida");
        let response = app
            .clone()
            .oneshot(request)
            .await
            .expect("a aplicação deveria responder");
        assert_eq!(response.status(), expected);
        if expected == StatusCode::OK {
            assert_eq!(
                response.headers()["access-control-allow-origin"],
                "https://frontend.example"
            );
        }
    }
}

#[test]
fn missing_or_empty_log_filter_keeps_info_default() {
    for log_filter in [None, Some(String::new())] {
        let config = AppConfig::from_values(Environment {
            log_filter,
            ..Environment::default()
        })
        .expect("o filtro deveria aceitar o padrão");
        assert_eq!(config.logging.filter.to_string(), "info");
    }
}
