use crate::app::build_app;
use crate::app::tests::support::{request, test_app};
use crate::config::http::HttpConfig;
use crate::infra::{http::cors::CorsConfig, turso::database::open_database};
use axum::http::header::{
    ACCESS_CONTROL_ALLOW_CREDENTIALS, ACCESS_CONTROL_ALLOW_HEADERS, ACCESS_CONTROL_ALLOW_METHODS,
    ACCESS_CONTROL_ALLOW_ORIGIN, ACCESS_CONTROL_REQUEST_HEADERS, ACCESS_CONTROL_REQUEST_METHOD,
    ALLOW, ORIGIN,
};
use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode},
    response::Response,
};
use tower::ServiceExt;

async fn cors_request(app: &Router, method: &str, path: &str, origin: &str) -> Response {
    let mut builder = Request::builder()
        .method(method)
        .uri(path)
        .header("host", "localhost")
        .header(ORIGIN, origin);

    if method == "OPTIONS" {
        builder = builder
            .header(ACCESS_CONTROL_REQUEST_METHOD, "POST")
            .header(ACCESS_CONTROL_REQUEST_HEADERS, "content-type");
    }

    app.clone()
        .oneshot(
            builder
                .body(Body::empty())
                .expect("a requisição deveria ser válida"),
        )
        .await
        .expect("o roteador deveria responder")
}

#[tokio::test]
async fn preflight_allows_local_frontends_and_explicit_methods_and_headers() {
    let app = test_app().await;

    for origin in ["http://localhost:5173", "http://127.0.0.1:5173"] {
        let response = cors_request(&app, "OPTIONS", "/tasks", origin).await;

        assert_eq!(response.status(), StatusCode::OK);
        let headers = response.headers();
        assert_eq!(headers[ACCESS_CONTROL_ALLOW_ORIGIN], origin);
        let methods: std::collections::BTreeSet<_> = headers[ACCESS_CONTROL_ALLOW_METHODS]
            .to_str()
            .expect("os métodos deveriam ser legíveis")
            .split(',')
            .map(str::trim)
            .collect();
        assert_eq!(
            methods,
            ["GET", "POST", "PUT", "DELETE"].into_iter().collect()
        );
        assert_eq!(headers[ACCESS_CONTROL_ALLOW_HEADERS], "content-type");
        assert!(!headers.contains_key(ACCESS_CONTROL_ALLOW_CREDENTIALS));
    }
}

#[tokio::test]
async fn allowed_origin_can_read_success_and_error_responses() {
    let app = test_app().await;
    let origin = "http://localhost:5173";

    for (method, path, status) in [
        ("GET", "/health", StatusCode::OK),
        ("POST", "/lists", StatusCode::UNSUPPORTED_MEDIA_TYPE),
        ("GET", "/rota-inexistente", StatusCode::NOT_FOUND),
        ("PATCH", "/lists", StatusCode::METHOD_NOT_ALLOWED),
    ] {
        let response = cors_request(&app, method, path, origin).await;

        assert_eq!(response.status(), status);
        assert_eq!(response.headers()[ACCESS_CONTROL_ALLOW_ORIGIN], origin);
        if status == StatusCode::METHOD_NOT_ALLOWED {
            assert!(response.headers().contains_key(ALLOW));
        }
    }
}

#[tokio::test]
async fn unknown_origins_receive_no_cors_authorization() {
    let app = test_app().await;

    for origin in [
        "https://untrusted.example.com",
        "http://localhost:5174",
        "http://localhost:5173.untrusted.example.com",
        "null",
    ] {
        for method in ["OPTIONS", "GET"] {
            let response = cors_request(&app, method, "/health", origin).await;

            assert_eq!(response.status(), StatusCode::OK);
            assert!(!response.headers().contains_key(ACCESS_CONTROL_ALLOW_ORIGIN));
        }
    }
}

#[tokio::test]
async fn configured_origins_replace_local_defaults() {
    let database = open_database(":memory:")
        .await
        .expect("o banco deveria abrir");
    let cors = "https://todo.example.com"
        .parse::<CorsConfig>()
        .expect("a origem deveria ser válida");
    let app = build_app(
        database,
        HttpConfig {
            cors,
            ..HttpConfig::default()
        },
    );

    let response = cors_request(&app, "OPTIONS", "/tasks", "https://todo.example.com").await;
    assert_eq!(
        response.headers()[ACCESS_CONTROL_ALLOW_ORIGIN],
        "https://todo.example.com"
    );

    let response = cors_request(&app, "OPTIONS", "/tasks", "http://localhost:5173").await;
    assert!(!response.headers().contains_key(ACCESS_CONTROL_ALLOW_ORIGIN));
}

#[tokio::test]
async fn requests_without_origin_do_not_receive_allow_origin_header() {
    let app = test_app().await;
    let response = request(&app, "GET", "/health", "").await;

    assert_eq!(response.status(), StatusCode::OK);
    assert!(!response.headers().contains_key(ACCESS_CONTROL_ALLOW_ORIGIN));
}

#[tokio::test]
async fn normalized_origins_authorize_browser_requests() {
    for (configured, origin) in [
        ("http://LOCALHOST:80", "http://localhost"),
        ("https://TODO.EXAMPLE.COM:443", "https://todo.example.com"),
        ("http://[::1]:80", "http://[::1]"),
        ("http://[::1]:5173", "http://[::1]:5173"),
    ] {
        let database = open_database(":memory:")
            .await
            .expect("o banco deveria abrir");
        let cors = configured
            .parse::<CorsConfig>()
            .expect("a origem deveria ser válida");
        let app = build_app(
            database,
            HttpConfig {
                cors,
                ..HttpConfig::default()
            },
        );

        for method in ["OPTIONS", "GET"] {
            let response = cors_request(&app, method, "/health", origin).await;
            assert_eq!(response.status(), StatusCode::OK);
            assert_eq!(response.headers()[ACCESS_CONTROL_ALLOW_ORIGIN], origin);
        }
        let response = cors_request(&app, "GET", "/health", "https://untrusted.example.com").await;
        assert!(!response.headers().contains_key(ACCESS_CONTROL_ALLOW_ORIGIN));
    }
}
