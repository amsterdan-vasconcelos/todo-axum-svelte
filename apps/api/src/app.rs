use crate::infra::turso::pool::DatabasePool;
use axum::{Json, Router, extract::DefaultBodyLimit, middleware, routing::get};
use tower::ServiceBuilder;
use tower_http::timeout::RequestBodyDeadlineLayer;

use utoipa_axum::router::OpenApiRouter;

use crate::infra::http::{
    concurrency::{self, RequestLimit},
    fallback, hosts, trace,
};
use crate::{
    app_state::AppState,
    config::http::{BODY_SIZE_LIMIT, BODY_TIMEOUT, HttpConfig},
    features,
};

pub(crate) fn build_app(pool: DatabasePool, config: HttpConfig) -> Router {
    let (app, openapi): (Router, _) = OpenApiRouter::new()
        .route("/health", get(health))
        .merge(features::list::infra::http::routes::router())
        .merge(features::task::infra::http::routes::router())
        .with_state(AppState::new(pool))
        .split_for_parts();

    // ServiceBuilder segue a ordem de entrada. A resposta percorre o caminho inverso.
    let middleware = ServiceBuilder::new()
        .layer(trace::layer())
        .layer(middleware::from_fn_with_state(
            config.hosts,
            hosts::validate,
        ))
        .layer(config.cors.into_layer())
        .layer(middleware::from_fn_with_state(
            RequestLimit::default(),
            concurrency::limit,
        ))
        .layer(RequestBodyDeadlineLayer::new(BODY_TIMEOUT))
        .layer(DefaultBodyLimit::max(BODY_SIZE_LIMIT));

    app.route(
        "/openapi.json",
        get(move || {
            let openapi = openapi.clone();
            async move { Json(openapi) }
        }),
    )
    .fallback(fallback::not_found)
    .method_not_allowed_fallback(fallback::method_not_allowed)
    .layer(middleware)
}

async fn health() -> &'static str {
    "API funcionando"
}

#[cfg(test)]
mod tests;
