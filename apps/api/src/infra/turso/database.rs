use thiserror::Error;
use turso::{Builder, Connection, Database};

use super::migrations;
use super::migrations::error::MigrationError;
use super::pool::{DatabasePool, PoolError};

use crate::config::database::BUSY_TIMEOUT;

#[derive(Debug, Error)]
pub(crate) enum DatabaseError {
    #[error("não foi possível abrir ou configurar o banco")]
    Connection(#[from] turso::Error),

    #[error(transparent)]
    Migration(#[from] MigrationError),

    #[error("não foi possível configurar o pool de conexões")]
    PoolBuild(#[from] deadpool::managed::BuildError),

    #[error("não foi possível obter uma conexão do pool")]
    Pool(#[from] PoolError),
}

pub(crate) async fn open_database(path: &str) -> Result<DatabasePool, DatabaseError> {
    let database = Builder::new_local(path).build().await?;
    let pool = DatabasePool::new(database)?;
    let mut connection = pool.get().await?;
    migrations::apply(&mut connection).await?;
    drop(connection);
    Ok(pool)
}

pub(crate) async fn connect(database: &Database) -> Result<Connection, turso::Error> {
    let connection = database.connect()?;
    connection.busy_timeout(BUSY_TIMEOUT)?;
    connection.execute("PRAGMA foreign_keys = ON", ()).await?;
    Ok(connection)
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod benchmark;
