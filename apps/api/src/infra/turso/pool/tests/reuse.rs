use super::*;

#[tokio::test]
async fn reuses_connection_after_success_and_sql_error() {
    let pool = pool(1).await;
    let connection = pool.get().await.expect("deveria haver vaga");
    connection
        .execute("CREATE TEMP TABLE marker (value INTEGER)", ())
        .await
        .expect("a tabela deveria ser criada");
    connection
        .execute("INSERT INTO marker VALUES (42)", ())
        .await
        .expect("o marcador deveria ser salvo");
    assert!(
        connection
            .execute("INSERT INTO missing_table VALUES (1)", ())
            .await
            .is_err()
    );
    drop(connection);

    let connection = pool
        .get()
        .await
        .expect("uma falha sem transação deveria permitir reuso");
    let mut rows = connection
        .query("SELECT value FROM marker", ())
        .await
        .expect("a tabela temporária deveria continuar existindo");
    let value: i64 = rows
        .next()
        .await
        .expect("a leitura deveria funcionar")
        .expect("o marcador deveria existir")
        .get(0)
        .expect("o valor deveria ser inteiro");
    assert_eq!(value, 42);
    assert_eq!(pool.inner.status().size, 1);
}

#[tokio::test]
async fn replaces_connection_if_foreign_keys_were_disabled() {
    let pool = pool(1).await;
    let connection = pool.get().await.expect("deveria haver vaga");
    connection
        .execute("CREATE TEMP TABLE marker (id INTEGER)", ())
        .await
        .expect("a tabela deveria ser criada");
    connection
        .execute("PRAGMA foreign_keys = OFF", ())
        .await
        .expect("o teste deveria alterar a configuração");
    drop(connection);

    let connection = pool
        .get()
        .await
        .expect("o pool deveria substituir a conexão inválida");
    assert!(connection.query("SELECT * FROM marker", ()).await.is_err());
    let mut rows = connection
        .query("PRAGMA foreign_keys", ())
        .await
        .expect("a configuração deveria ser consultada");
    let enabled: i64 = rows
        .next()
        .await
        .expect("a leitura deveria funcionar")
        .expect("o valor deveria existir")
        .get(0)
        .expect("o valor deveria ser inteiro");
    assert_eq!(enabled, 1);
}
