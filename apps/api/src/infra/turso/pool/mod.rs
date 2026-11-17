mod connection;
mod manager;

use deadpool::{Runtime, managed};
use turso::Database;

use crate::config::database::{
    POOL_CREATE_TIMEOUT, POOL_RECYCLE_TIMEOUT, POOL_SIZE, POOL_WAIT_TIMEOUT,
};

pub(crate) use connection::PooledConnection;
use manager::ConnectionManager;

pub(crate) type PoolError = managed::PoolError<turso::Error>;

#[derive(Clone)]
pub(crate) struct DatabasePool {
    inner: managed::Pool<ConnectionManager>,
    #[cfg(test)]
    database: Database,
}

impl DatabasePool {
    pub(crate) fn new(database: Database) -> Result<Self, managed::BuildError> {
        Self::with_limits(database, POOL_SIZE, POOL_WAIT_TIMEOUT)
    }

    fn with_limits(
        database: Database,
        size: usize,
        wait_timeout: std::time::Duration,
    ) -> Result<Self, managed::BuildError> {
        let manager = ConnectionManager::new(database.clone());
        let inner = managed::Pool::builder(manager)
            .max_size(size)
            .wait_timeout(Some(wait_timeout))
            .create_timeout(Some(POOL_CREATE_TIMEOUT))
            .recycle_timeout(Some(POOL_RECYCLE_TIMEOUT))
            .runtime(Runtime::Tokio1)
            .build()?;

        Ok(Self {
            inner,
            #[cfg(test)]
            database,
        })
    }

    pub(crate) async fn get(&self) -> Result<PooledConnection, PoolError> {
        self.inner.get().await.map(PooledConnection::new)
    }

    // Somente testes e medições podem abrir conexões fora do pool.
    #[cfg(test)]
    pub(crate) fn raw(&self) -> &Database {
        &self.database
    }
}

#[cfg(test)]
mod tests;
