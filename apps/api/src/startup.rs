use tokio::{net::TcpListener, runtime::Builder};

use crate::{
    app,
    config::{self, AppConfig},
    infra::{
        self,
        http::server::{self, ServerError},
    },
};

pub(crate) use error::StartupError;

mod error;

pub(crate) fn run() -> Result<(), StartupError> {
    // O ambiente é carregado antes de criar as threads do runtime Tokio.
    config::dotenv::load()?;
    let config = AppConfig::from_env()?;
    infra::telemetry::init(config.logging.filter).map_err(StartupError::Logging)?;

    let runtime = Builder::new_multi_thread()
        .enable_all()
        .build()
        .map_err(StartupError::Runtime)?;

    let result = runtime.block_on(serve(config.server, config.database, config.http));
    if matches!(
        &result,
        Err(StartupError::Server(ServerError::ShutdownTimeout))
    ) {
        // Não espera por tarefas remanescentes após esgotar o prazo de encerramento.
        runtime.shutdown_background();
    }
    result
}

async fn serve(
    server: config::server::ServerConfig,
    database: config::database::DatabaseConfig,
    http: config::http::HttpConfig,
) -> Result<(), StartupError> {
    let pool = infra::turso::database::open_database(&database.path)
        .await
        .map_err(|source| StartupError::Database {
            path: database.path,
            source,
        })?;
    let app = app::build_app(pool, http);
    let shutdown = infra::shutdown::signal().map_err(StartupError::ShutdownSignal)?;

    let listener = TcpListener::bind(server.bind_address)
        .await
        .map_err(|source| StartupError::Bind {
            address: server.bind_address,
            source,
        })?;
    let address = listener.local_addr().map_err(StartupError::LocalAddress)?;
    tracing::info!(%address, "API iniciada");

    server::serve(listener, app, shutdown).await?;

    tracing::info!("API encerrada");
    Ok(())
}
