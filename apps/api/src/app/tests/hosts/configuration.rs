use super::*;
use crate::config::http::HttpConfig;
use crate::{
    app::build_app,
    infra::{http::hosts::HostsConfig, turso::database::open_database},
};

#[tokio::test]
async fn configured_hosts_replace_defaults_independently_of_cors() {
    let database = open_database(":memory:")
        .await
        .expect("o banco deveria abrir");
    let hosts = "api.example"
        .parse::<HostsConfig>()
        .expect("a configuração deveria ser válida");
    let app = build_app(
        database,
        HttpConfig {
            hosts,
            ..HttpConfig::default()
        },
    );
    assert_eq!(
        send(
            &app,
            host_request("GET", "/health", &["API.EXAMPLE:8000"], "")
        )
        .await
        .status(),
        StatusCode::OK
    );
    assert_rejected(
        send(&app, host_request("GET", "/health", &["localhost"], "")).await,
        StatusCode::FORBIDDEN,
    )
    .await;
}
