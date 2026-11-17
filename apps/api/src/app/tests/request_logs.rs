use crate::app::tests::support::{request, test_app};
use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode},
};
use std::{
    io,
    sync::{Arc, Mutex, Once},
};
use tower::ServiceExt;
use tracing::instrument::WithSubscriber;
use tracing_subscriber::EnvFilter;

use crate::infra::http::{error::ApiError, trace};

mod paths;

#[derive(Clone, Default)]
struct LogOutput(Arc<Mutex<Vec<u8>>>);

impl io::Write for LogOutput {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0
            .lock()
            .expect("o buffer de logs deveria estar disponível")
            .extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl LogOutput {
    fn text(&self) -> String {
        String::from_utf8(
            self.0
                .lock()
                .expect("o buffer deveria estar disponível")
                .clone(),
        )
        .expect("os logs deveriam ser UTF-8")
    }
}

fn subscriber(output: LogOutput, directives: &str) -> impl tracing::Subscriber + Send + Sync {
    initialize_test_tracing();

    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_new(directives).expect("o filtro deveria ser válido"))
        .with_ansi(false)
        .without_time()
        .with_writer(move || output.clone())
        .finish()
}

fn initialize_test_tracing() {
    static INITIALIZE: Once = Once::new();

    INITIALIZE.call_once(|| {
        // O registry global é silencioso e mantém os callsites ativos quando outros
        // testes em paralelo emitem eventos fora dos subscribers locais de captura.
        tracing::subscriber::set_global_default(tracing_subscriber::registry())
            .expect("o subscriber global de testes deveria ser inicializado uma única vez");
    });
}

#[tokio::test]
async fn request_log_has_method_path_status_and_latency_without_request_contents() {
    let app = test_app().await;
    let output = LogOutput::default();
    let request = Request::builder()
        .method("POST")
        .uri("/lists?private_query=hidden")
        .header("host", "localhost")
        .header("content-type", "application/json")
        .header("x-private-header", "hidden-header-value")
        .body(Body::from(r#"{"name":"private-body-value"}"#))
        .expect("a requisição deveria ser válida");

    let response = app
        .oneshot(request)
        .with_subscriber(subscriber(output.clone(), "info"))
        .await
        .expect("o roteador deveria responder");

    assert_eq!(response.status(), StatusCode::CREATED);
    let logs = output.text();
    for field in ["method=POST", "path=/lists", "status=201", "latency_ms="] {
        assert!(logs.contains(field), "campo ausente: {field}; logs: {logs}");
    }
    for content in ["private_query", "hidden-header-value", "private-body-value"] {
        assert!(
            !logs.contains(content),
            "conteúdo indevido nos logs: {content}"
        );
    }
}

#[tokio::test]
async fn internal_error_is_logged_in_request_span() {
    let app = Router::new()
        .route(
            "/failure",
            axum::routing::get(|| async {
                ApiError::Internal(Box::new(io::Error::other("falha simulada no banco")))
            }),
        )
        .layer(trace::layer());
    let output = LogOutput::default();

    let response = request(&app, "GET", "/failure", "")
        .with_subscriber(subscriber(output.clone(), "info"))
        .await;

    assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
    let logs = output.text();
    let error = logs
        .lines()
        .find(|line| line.contains("erro interno ao atender requisição"))
        .expect("o erro interno deveria ser registrado");
    assert!(error.contains("method=GET"));
    assert!(error.contains("path=/failure"));
    assert!(
        logs.contains("status=500"),
        "resposta ausente nos logs: {logs}"
    );
}

#[tokio::test]
async fn warn_filter_suppresses_info_request_logs() {
    let app = test_app().await;
    let output = LogOutput::default();

    let response = request(&app, "GET", "/health", "")
        .with_subscriber(subscriber(output.clone(), "warn"))
        .await;

    assert_eq!(response.status(), StatusCode::OK);
    assert!(output.text().is_empty());
}

#[test]
fn captures_event_first_used_on_thread_without_local_subscriber() {
    fn emit_probe() {
        tracing::info!("evento de diagnóstico do teste");
    }

    let output = LogOutput::default();
    let dispatch = tracing::Dispatch::new(subscriber(output.clone(), "info"));

    std::thread::spawn(emit_probe)
        .join()
        .expect("a thread sem captura local deveria terminar");
    assert!(output.text().is_empty());

    tracing::dispatcher::with_default(&dispatch, emit_probe);

    assert!(output.text().contains("evento de diagnóstico do teste"));
}
