use std::time::Duration;

use axum::{
    body::Body,
    extract::MatchedPath,
    http::{Request, Response},
};
use tower_http::trace::{HttpMakeClassifier, TraceLayer};
use tracing::Span;

type RequestSpan = fn(&Request<Body>) -> Span;
type ResponseLogger = fn(&Response<Body>, Duration, &Span);

pub(crate) fn layer() -> TraceLayer<HttpMakeClassifier, RequestSpan, (), ResponseLogger> {
    TraceLayer::new_for_http()
        .make_span_with(request_span as RequestSpan)
        .on_request(())
        .on_response(log_response as ResponseLogger)
}

fn request_span(request: &Request<Body>) -> Span {
    let path = request
        .extensions()
        .get::<MatchedPath>()
        .map(MatchedPath::as_str)
        .unwrap_or("<unmatched>");

    tracing::info_span!(
        "http_request",
        method = %request.method(),
        path = %path,
    )
}

fn log_response(response: &Response<Body>, latency: Duration, span: &Span) {
    tracing::info!(
        parent: span,
        status = response.status().as_u16(),
        latency_ms = latency.as_secs_f64() * 1_000.0,
        "requisição concluída",
    );
}
