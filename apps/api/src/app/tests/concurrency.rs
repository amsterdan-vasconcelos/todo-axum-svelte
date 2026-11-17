use super::support::{json_body, request, test_app};
use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode},
    response::Response,
};
use futures_util::stream;
use serde_json::json;
use std::{io, task::Poll, time::Duration};
use tokio::{sync::mpsc, task::JoinHandle};
use tower::ServiceExt;

async fn occupy_capacity(app: &Router) -> Vec<JoinHandle<Response>> {
    let (sender, mut receiver) = mpsc::channel(32);
    let mut handles = Vec::new();
    for index in 0..32 {
        let sender = sender.clone();
        let mut started = false;
        let body = Body::from_stream(stream::poll_fn(move |_| {
            if !started {
                sender
                    .try_send(())
                    .expect("a leitura deveria ser sinalizada");
                started = true;
            }
            Poll::<Option<Result<String, io::Error>>>::Pending
        }));
        let request = Request::builder()
            .method("POST")
            .uri(if index % 2 == 0 { "/lists" } else { "/tasks" })
            .header("host", "localhost")
            .header("content-type", "application/json")
            .body(body)
            .expect("a requisição deveria ser válida");
        let app = app.clone();
        handles.push(tokio::spawn(async move {
            app.oneshot(request)
                .await
                .expect("o roteador deveria responder")
        }));
    }
    for _ in 0..32 {
        tokio::time::timeout(Duration::from_secs(2), receiver.recv())
            .await
            .expect("as requisições deveriam iniciar")
            .expect("a leitura deveria ser sinalizada");
    }
    handles
}

async fn assert_overloaded(app: &Router) {
    let response = tokio::time::timeout(Duration::from_secs(2), request(app, "GET", "/lists", ""))
        .await
        .expect("o excesso deveria ser rejeitado sem fila de espera");
    assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(
        json_body(response).await,
        json!({"code":"overloaded","message":"API ocupada; tente novamente"})
    );
}

mod capacity;
mod recovery;
