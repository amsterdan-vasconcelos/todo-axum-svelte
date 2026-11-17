use turso::{
    Connection,
    transaction::{Transaction, TransactionBehavior},
};

use self::{error::MigrationError, history::applied_count};

pub(super) mod error;
mod history;

const MIGRATIONS: &[(i64, &str)] = &[
    (1, include_str!("migrations/0001_create_lists.sql")),
    (2, include_str!("migrations/0002_create_tasks.sql")),
    (3, include_str!("migrations/0003_index_listings.sql")),
];

pub(super) async fn apply(connection: &mut Connection) -> Result<(), MigrationError> {
    apply_migrations(connection, MIGRATIONS).await
}

async fn apply_migrations(
    connection: &mut Connection,
    migrations: &[(i64, &str)],
) -> Result<(), MigrationError> {
    let transaction = connection
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .await?;

    match apply_pending(&transaction, migrations).await {
        Ok(()) => {
            transaction.commit().await?;
            Ok(())
        }
        Err(error) => {
            if let Err(rollback_error) = transaction.rollback().await {
                tracing::error!(
                    error = ?rollback_error,
                    migration_error = ?error,
                    "falha ao desfazer a transação de migrations"
                );
            }
            Err(error)
        }
    }
}

async fn apply_pending(
    transaction: &Transaction<'_>,
    migrations: &[(i64, &str)],
) -> Result<(), MigrationError> {
    transaction
        .execute(
            "CREATE TABLE IF NOT EXISTS schema_migrations (version INTEGER PRIMARY KEY NOT NULL)",
            (),
        )
        .await?;

    let applied = applied_count(transaction, migrations).await?;

    for &(version, sql) in &migrations[applied..] {
        apply_one(transaction, version, sql)
            .await
            .map_err(|source| MigrationError::Apply { version, source })?;
    }

    Ok(())
}

async fn apply_one(
    transaction: &Transaction<'_>,
    version: i64,
    sql: &str,
) -> Result<(), turso::Error> {
    transaction.execute_batch(sql).await?;
    transaction
        .execute(
            "INSERT INTO schema_migrations (version) VALUES (?1)",
            [version],
        )
        .await?;
    Ok(())
}

#[cfg(test)]
mod tests;
