use turso::transaction::Transaction;

use super::error::MigrationError;

pub(super) async fn applied_count(
    transaction: &Transaction<'_>,
    migrations: &[(i64, &str)],
) -> Result<usize, MigrationError> {
    let mut rows = transaction
        .query("SELECT version FROM schema_migrations ORDER BY version", ())
        .await?;
    let mut applied = Vec::new();

    while let Some(row) = rows.next().await? {
        applied.push(row.get::<i64>(0)?);
    }

    let known: Vec<_> = migrations.iter().map(|&(version, _)| version).collect();
    if !known.starts_with(&applied) {
        return Err(MigrationError::InvalidHistory { applied, known });
    }

    Ok(applied.len())
}
