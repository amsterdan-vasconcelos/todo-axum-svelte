use deadpool::managed::{Manager, Metrics, RecycleError, RecycleResult};
use turso::{Connection, Database};

use crate::config::database::BUSY_TIMEOUT;
use crate::infra::turso::database::connect;

#[derive(Debug)]
pub(super) struct ConnectionManager {
    database: Database,
}

impl ConnectionManager {
    pub(super) fn new(database: Database) -> Self {
        Self { database }
    }
}

impl Manager for ConnectionManager {
    type Type = Connection;
    type Error = turso::Error;

    async fn create(&self) -> Result<Connection, Self::Error> {
        connect(&self.database).await
    }

    async fn recycle(
        &self,
        connection: &mut Connection,
        _: &Metrics,
    ) -> RecycleResult<Self::Error> {
        if !connection.is_autocommit()? {
            return Err(RecycleError::message("conexão com transação pendente"));
        }

        connection.busy_timeout(BUSY_TIMEOUT)?;
        // A consulta verifica a conexão pelo fluxo normal do driver e confirma
        // a configuração que garante as constraints e o ON DELETE CASCADE.
        let mut rows = connection.query("PRAGMA foreign_keys", ()).await?;
        let enabled = match rows.next().await? {
            Some(row) => row.get::<i64>(0)?,
            None => return Err(RecycleError::message("foreign_keys sem resultado")),
        };
        while rows.next().await?.is_some() {}
        if enabled != 1 {
            return Err(RecycleError::message(
                "conexão com foreign_keys desabilitado",
            ));
        }
        Ok(())
    }
}
