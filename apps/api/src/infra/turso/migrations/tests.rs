use super::*;
use turso::Builder;

async fn connection() -> Connection {
    let database = Builder::new_local(":memory:")
        .build()
        .await
        .expect("o banco deveria abrir");
    database.connect().expect("a conexão deveria abrir")
}

async fn versions(connection: &Connection) -> Vec<i64> {
    let mut rows = connection
        .query("SELECT version FROM schema_migrations ORDER BY version", ())
        .await
        .expect("o histórico deveria ser consultado");
    let mut versions = Vec::new();
    while let Some(row) = rows.next().await.expect("a linha deveria ser legível") {
        versions.push(row.get(0).expect("a versão deveria ser um inteiro"));
    }
    versions
}

async fn table_exists(connection: &Connection, name: &str) -> bool {
    let mut rows = connection
        .query(
            "SELECT name FROM sqlite_schema WHERE type = 'table' AND name = ?1",
            [name],
        )
        .await
        .expect("o catálogo deveria ser consultado");
    rows.next()
        .await
        .expect("a linha deveria ser legível")
        .is_some()
}

#[tokio::test]
async fn migrations_can_run_again_without_losing_existing_lists() {
    let database = Builder::new_local(":memory:")
        .build()
        .await
        .expect("o banco em memória deveria abrir");
    let mut connection = database
        .connect()
        .expect("a conexão de teste deveria abrir");
    // Reproduz a estrutura criada antes de introduzirmos migrations.
    connection
        .execute_batch(include_str!("0001_create_lists.sql"))
        .await
        .expect("a estrutura anterior deveria ser criada");
    connection
        .execute(
            "INSERT INTO lists (id, name) VALUES (?1, ?2)",
            ["existing-id", "Compras"],
        )
        .await
        .expect("a lista anterior deveria ser salva");

    apply(&mut connection)
        .await
        .expect("as migrations deveriam ser aplicadas");
    apply(&mut connection)
        .await
        .expect("reaplicar migrations deveria funcionar");

    let mut rows = connection
        .query("SELECT name FROM lists", ())
        .await
        .expect("a consulta da lista preservada deveria funcionar");
    assert_eq!(
        rows.next()
            .await
            .expect("a leitura da linha deveria funcionar")
            .expect("a lista anterior deveria continuar existindo")
            .get::<String>(0)
            .expect("a coluna de nome deveria conter texto"),
        "Compras"
    );
    let mut rows = connection
        .query("SELECT COUNT(*) FROM schema_migrations", ())
        .await
        .expect("a consulta das versões deveria funcionar");
    assert_eq!(
        rows.next()
            .await
            .expect("a leitura da contagem deveria funcionar")
            .expect("a consulta deveria retornar a contagem")
            .get::<i64>(0)
            .expect("a contagem de versões deveria ser um inteiro"),
        MIGRATIONS.len() as i64
    );
}

mod history;
mod indexes;
mod rollback;
