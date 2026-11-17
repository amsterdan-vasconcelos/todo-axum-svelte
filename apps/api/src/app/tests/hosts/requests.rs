use super::*;
use crate::app::tests::support::test_app;
use axum::http::{HeaderValue, header::HOST};

#[tokio::test]
async fn accepts_local_hosts_with_ports_and_normalized_names() {
    let app = test_app().await;
    for host in [
        "localhost",
        "LOCALHOST:8000",
        "localhost.",
        "127.0.0.1:8123",
        "[::1]",
        "[0:0:0:0:0:0:0:1]:8000",
    ] {
        let response = send(&app, host_request("GET", "/health", &[host], "")).await;
        assert_eq!(response.status(), StatusCode::OK, "host: {host}");
    }
}

#[tokio::test]
async fn rejects_unknown_hosts_on_routes_fallbacks_and_cors_preflights() {
    let app = test_app().await;
    for host in [
        "attacker.example",
        "localhost.attacker.example",
        "127.0.0.1.attacker.example",
    ] {
        for (method, path) in [
            ("GET", "/health"),
            ("GET", "/openapi.json"),
            ("GET", "/lists"),
            ("GET", "/unknown"),
            ("OPTIONS", "/tasks"),
        ] {
            let mut request = host_request(method, path, &[host], "");
            request
                .headers_mut()
                .insert("origin", HeaderValue::from_static("http://localhost:5173"));
            request.headers_mut().insert(
                "access-control-request-method",
                HeaderValue::from_static("POST"),
            );
            assert_rejected(send(&app, request).await, StatusCode::FORBIDDEN).await;
        }
    }
}

#[tokio::test]
async fn rejects_missing_duplicate_and_malformed_hosts() {
    let app = test_app().await;
    for hosts in [
        vec![],
        vec!["localhost", "localhost"],
        vec!["localhost", "attacker.example"],
        vec![""],
        vec!["localhost:"],
        vec!["localhost:abc"],
        vec!["localhost:65536"],
        vec!["localhost:+80"],
        vec!["user@localhost"],
        vec!["%6cocalhost"],
        vec!["localhost,localhost"],
        vec!["[invalid]"],
        vec!["[::1]:abc"],
    ] {
        assert_rejected(
            send(&app, host_request("GET", "/health", &hosts, "")).await,
            StatusCode::BAD_REQUEST,
        )
        .await;
    }
    let mut request = host_request("GET", "/health", &[], "");
    request.headers_mut().insert(
        HOST,
        HeaderValue::from_bytes(b"\xff").expect("o valor deveria ser representável"),
    );
    assert_rejected(send(&app, request).await, StatusCode::BAD_REQUEST).await;
}

#[tokio::test]
async fn forwarded_headers_and_origin_do_not_override_host_validation() {
    let app = test_app().await;
    let mut request = host_request("GET", "/lists", &["attacker.example"], "");
    for (name, value) in [
        ("x-forwarded-host", "localhost"),
        ("forwarded", "host=localhost"),
        ("origin", "http://localhost:5173"),
        ("sec-fetch-site", "same-origin"),
    ] {
        request
            .headers_mut()
            .insert(name, HeaderValue::from_static(value));
    }
    assert_rejected(send(&app, request).await, StatusCode::FORBIDDEN).await;
}
