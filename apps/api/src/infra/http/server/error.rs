use crate::config::server::SHUTDOWN_TIMEOUT;
use std::io;
use thiserror::Error;

#[derive(Debug, Error)]
pub(crate) enum ServerError {
    #[error("falha ao executar o servidor HTTP")]
    Io(#[source] io::Error),
    #[error("o encerramento gracioso excedeu {} segundos; o servidor foi encerrado à força", SHUTDOWN_TIMEOUT.as_secs())]
    ShutdownTimeout,
}
