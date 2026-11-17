use super::*;
use axum::{http::StatusCode, routing::get};
use std::{future::pending, io::Write, net::TcpStream, sync::Arc, time::Duration};
use tokio::{
    sync::{Notify, oneshot},
    time::Instant,
};

#[tokio::test(start_paused = true)]
async fn shutdown_deadline_starts_at_signal_and_expires_after_15_seconds() {
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("a porta deveria abrir");
    let address = listener
        .local_addr()
        .expect("o endereço deveria estar disponível");
    let started = Arc::new(Notify::new());
    let handler_started = started.clone();
    let app = Router::new().route(
        "/slow",
        get(move || {
            let started = handler_started.clone();
            async move {
                started.notify_one();
                pending::<StatusCode>().await
            }
        }),
    );
    let (sender, receiver) = oneshot::channel();
    let server = tokio::spawn(serve(listener, app, async move {
        receiver.await.expect("o sinal deveria ser enviado");
    }));
    let mut client = TcpStream::connect(address).expect("a conexão deveria abrir");
    client
        .write_all(b"GET /slow HTTP/1.1\r\nHost: localhost\r\n\r\n")
        .expect("a requisição deveria ser enviada");
    started.notified().await;

    tokio::time::advance(Duration::from_secs(60)).await;
    assert!(
        !server.is_finished(),
        "o prazo não deve começar antes do sinal"
    );
    let signaled_at = Instant::now();
    sender.send(()).expect("o sinal deveria chegar ao servidor");
    tokio::task::yield_now().await;
    tokio::time::advance(Duration::from_secs(14)).await;
    assert!(!server.is_finished());
    tokio::time::advance(Duration::from_secs(1)).await;

    let result = server.await.expect("a tarefa do servidor deveria terminar");
    assert!(matches!(result, Err(ServerError::ShutdownTimeout)));
    assert_eq!(signaled_at.elapsed(), Duration::from_secs(15));
}
