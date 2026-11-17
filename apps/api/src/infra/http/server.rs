use std::{future::Future, net::SocketAddr};

use axum::Router;
use axum_server::{Handle, Server};
use tokio::{net::TcpListener, time::sleep};

use crate::config::server::{HEADER_READ_TIMEOUT, SHUTDOWN_TIMEOUT};
pub(crate) use error::ServerError;
mod error;

mod connections;
use connections::ConnectionLimit;

pub(crate) async fn serve(
    listener: TcpListener,
    app: Router,
    signal: impl Future<Output = ()> + Send + 'static,
) -> Result<(), ServerError> {
    let handle = Handle::new();
    let server = build_server(listener)
        .handle(handle.clone())
        .serve(app.into_make_service());
    let deadline = async {
        signal.await;
        handle.graceful_shutdown(None);
        sleep(SHUTDOWN_TIMEOUT).await;
    };

    tokio::select! {
        biased;
        result = server => result.map_err(ServerError::Io),
        () = deadline => {
            handle.shutdown();
            tracing::error!("prazo de encerramento gracioso esgotado; forçando encerramento");
            Err(ServerError::ShutdownTimeout)
        }
    }
}

fn build_server(listener: TcpListener) -> Server<SocketAddr, ConnectionLimit> {
    // Evita a detecção de protocolo antes de iniciar o prazo dos cabeçalhos.
    let mut server = Server::from_listener(listener)
        .acceptor(ConnectionLimit::default())
        .http1_only();
    server
        .http_builder()
        .http1()
        .header_read_timeout(HEADER_READ_TIMEOUT);
    server
}

#[cfg(test)]
mod tests;
