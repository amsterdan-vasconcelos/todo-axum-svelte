use super::*;

#[tokio::test]
async fn failure_rolls_back_all_pending_migrations_and_preserves_previous_data() {
    let mut connection = connection().await;
    apply_migrations(&mut connection, &MIGRATIONS[..1])
        .await
        .expect("a primeira migration deveria ser aplicada");
    connection
        .execute(
            "INSERT INTO lists (id, name) VALUES ('existing-id', 'Compras')",
            (),
        )
        .await
        .expect("a lista anterior deveria ser salva");

    let migrations = [
        MIGRATIONS[0],
        (2, "CREATE TABLE pending (id INTEGER);"),
        (
            3,
            "CREATE TABLE partial (id INTEGER);
             UPDATE lists SET name = 'Alterado';
             INSERT INTO nonexistent_table VALUES (1);",
        ),
    ];
    let error = apply_migrations(&mut connection, &migrations)
        .await
        .expect_err("a migration inválida deveria falhar");

    assert!(matches!(error, MigrationError::Apply { version: 3, .. }));
    assert!(std::error::Error::source(&error).is_some());
    assert!(
        connection
            .is_autocommit()
            .expect("a transação deveria estar encerrada")
    );
    assert_eq!(versions(&connection).await, vec![1]);
    assert!(!table_exists(&connection, "pending").await);
    assert!(!table_exists(&connection, "partial").await);

    {
        let mut rows = connection
            .query("SELECT name FROM lists WHERE id = 'existing-id'", ())
            .await
            .expect("a lista deveria ser consultada");
        let row = rows
            .next()
            .await
            .expect("a leitura deveria funcionar")
            .expect("a lista deveria existir");
        assert_eq!(
            row.get::<String>(0).expect("o nome deveria ser texto"),
            "Compras"
        );
    }

    apply(&mut connection)
        .await
        .expect("a conexão deveria permitir uma nova tentativa com migrations válidas");
    assert_eq!(versions(&connection).await, vec![1, 2, 3]);
}

#[tokio::test]
async fn failure_on_fresh_database_also_rolls_back_migration_ledger() {
    let mut connection = connection().await;
    let migrations = [
        MIGRATIONS[0],
        (
            2,
            "CREATE TABLE partial (id INTEGER);
             INSERT INTO nonexistent_table VALUES (1);",
        ),
    ];

    let error = apply_migrations(&mut connection, &migrations)
        .await
        .expect_err("a migration inválida deveria falhar");

    assert!(matches!(error, MigrationError::Apply { version: 2, .. }));
    assert!(!table_exists(&connection, "lists").await);
    assert!(!table_exists(&connection, "partial").await);
    assert!(!table_exists(&connection, "schema_migrations").await);
}

#[tokio::test]
async fn preserves_migration_error_when_rollback_also_fails() {
    let mut connection = connection().await;
    // Encerra a transação dentro do SQL para fazer o rollback do runner falhar.
    // Em seguida, provoca a falha original que deve continuar sendo retornada.
    let migrations = [(
        1,
        "ROLLBACK; INSERT INTO missing_migration_table VALUES (1);",
    )];

    let error = apply_migrations(&mut connection, &migrations)
        .await
        .expect_err("a migration deveria falhar");

    assert!(
        matches!(&error, MigrationError::Apply { version: 1, .. }),
        "erro original substituído: {error:?}"
    );
    let source =
        std::error::Error::source(&error).expect("a causa original deveria ser preservada");
    assert!(
        source.to_string().contains("missing_migration_table"),
        "causa inesperada: {source}"
    );
}
