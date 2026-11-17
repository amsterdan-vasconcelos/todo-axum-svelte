use super::*;
use crate::app::tests::support::test_app;
use axum::http::Version;

#[tokio::test]
async fn validates_absolute_uri_and_rejects_conflicting_authorities() {
    let app = test_app().await;
    for (uri, host) in [
        ("http://attacker.example/lists", "localhost"),
        ("http://localhost/lists", "attacker.example"),
        ("http://localhost/health", "127.0.0.1"),
        ("http://localhost:8000/health", "localhost:9000"),
        ("http://user@localhost/health", "localhost"),
    ] {
        assert_rejected(
            send(&app, host_request("GET", uri, &[host], "")).await,
            StatusCode::BAD_REQUEST,
        )
        .await;
    }
    for (uri, host) in [
        ("http://LOCALHOST/health", "localhost:80"),
        ("https://localhost:443/health", "localhost"),
        ("http://[0:0:0:0:0:0:0:1]/health", "[::1]:80"),
    ] {
        assert_eq!(
            send(&app, host_request("GET", uri, &[host], ""))
                .await
                .status(),
            StatusCode::OK
        );
    }
    assert_rejected(
        send(
            &app,
            host_request(
                "GET",
                "http://attacker.example/health",
                &["attacker.example"],
                "",
            ),
        )
        .await,
        StatusCode::FORBIDDEN,
    )
    .await;
}

#[tokio::test]
async fn validates_http2_authority_without_requiring_a_host_header() {
    let app = test_app().await;
    for (uri, status) in [
        ("http://localhost/health", StatusCode::OK),
        ("http://attacker.example/health", StatusCode::FORBIDDEN),
    ] {
        let mut request = host_request("GET", uri, &[], "");
        *request.version_mut() = Version::HTTP_2;
        let response = send(&app, request).await;
        assert_eq!(response.status(), status);
    }
}
