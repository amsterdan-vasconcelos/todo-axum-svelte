use std::{error::Error as StdError, io, net::SocketAddr};

use thiserror::Error;

use crate::{
    config::ConfigError,
    infra::{http::server::ServerError, turso::database::DatabaseError},
};

#[derive(Debug, Error)]
pub(crate) enum StartupError {
    #[error("não foi possível carregar o arquivo .env")]
    Dotenv(#[from] dotenvy::Error),

    #[error("não foi possível configurar os logs; verifique RUST_LOG")]
    Logging(#[source] Box<dyn StdError + Send + Sync>),

    #[error("não foi possível carregar a configuração da API")]
    Config(#[from] ConfigError),

    #[error("não foi possível inicializar o runtime Tokio")]
    Runtime(#[source] io::Error),

    #[error("não foi possível registrar os sinais de encerramento")]
    ShutdownSignal(#[source] io::Error),

    #[error("não foi possível inicializar o banco em {path}")]
    Database {
        path: String,
        #[source]
        source: DatabaseError,
    },

    #[error("não foi possível abrir {address}, definido em API_BIND_ADDRESS")]
    Bind {
        address: SocketAddr,
        #[source]
        source: io::Error,
    },

    #[error("não foi possível obter o endereço do servidor")]
    LocalAddress(#[source] io::Error),

    #[error(transparent)]
    Server(#[from] ServerError),
}

impl StartupError {
    pub(crate) fn report(&self) -> String {
        let mut message = format!("não foi possível executar a API:\n  {self}");
        let mut cause = self.source();

        while let Some(error) = cause {
            message.push_str("\n  causado por: ");
            message.push_str(&error.to_string());
            cause = error.source();
        }

        message
    }
}
