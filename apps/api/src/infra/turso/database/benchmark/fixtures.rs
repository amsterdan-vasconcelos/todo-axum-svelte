use std::io;
use tempfile::TempDir;

use turso::Database;
use uuid::Uuid;

use crate::infra::turso::database::{connect, open_database};

pub(super) const LIST_ID: &str = "00000000-0000-4000-8000-000000000001";

pub(super) struct Fixture {
    // Os campos são descartados nesta ordem: banco primeiro, diretório depois.
    pub database: Database,
    _directory: TempDir,
}

impl Fixture {
    pub async fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let directory = tempfile::Builder::new()
            .prefix("todo-api-db-cost-")
            .tempdir()?;
        let path = directory.path().join("benchmark.db");
        let path = path
            .to_str()
            .ok_or_else(|| io::Error::other("caminho inválido"))?;
        let pool = open_database(path).await?;
        let database = pool.raw().clone();
        drop(pool);
        let mut connection = connect(&database).await?;
        let transaction = connection.transaction().await?;

        for index in 0..100_u128 {
            let id = if index == 0 {
                LIST_ID.to_string()
            } else {
                Uuid::from_u128(index).to_string()
            };
            transaction
                .execute(
                    "INSERT INTO lists (id, name) VALUES (?1, ?2)",
                    [id, format!("Lista {index:04}")],
                )
                .await?;
        }
        let description = "Benchmark de tarefas Rust. ".repeat(20);
        let description = &description[..256];
        for index in 0..200_u128 {
            transaction
                .execute(
                    "INSERT INTO tasks (id, list_id, name, description) VALUES (?1, ?2, ?3, ?4)",
                    turso::params![
                        Uuid::from_u128(index + 1000).to_string(),
                        LIST_ID,
                        format!("Tarefa {index:04}"),
                        description
                    ],
                )
                .await?;
        }
        transaction.commit().await?;
        drop(connection);
        Ok(Self {
            database,
            _directory: directory,
        })
    }
}
