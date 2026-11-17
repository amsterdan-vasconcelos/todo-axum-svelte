use super::*;

#[tokio::test]
async fn accepts_valid_prefixes_and_applies_only_pending_migrations() {
    for applied in 0..=MIGRATIONS.len() {
        let mut connection = connection().await;
        apply_migrations(&mut connection, &MIGRATIONS[..applied])
            .await
            .expect("o prefixo deveria ser aplicado");

        apply(&mut connection)
            .await
            .expect("as migrations pendentes deveriam ser aplicadas");

        assert_eq!(versions(&connection).await, vec![1, 2, 3]);
        assert!(table_exists(&connection, "lists").await);
        assert!(table_exists(&connection, "tasks").await);
    }
}

#[tokio::test]
async fn rejects_unknown_version_before_applying_pending_migrations() {
    let mut connection = connection().await;
    apply_migrations(&mut connection, &MIGRATIONS[..1])
        .await
        .expect("a primeira migration deveria ser aplicada");
    connection
        .execute("INSERT INTO schema_migrations (version) VALUES (999)", ())
        .await
        .expect("o histórico de teste deveria ser preparado");

    let error = apply(&mut connection)
        .await
        .expect_err("a versão desconhecida deveria ser rejeitada");

    assert!(matches!(
        error,
        MigrationError::InvalidHistory { applied, known }
            if applied == [1, 999] && known == [1, 2, 3]
    ));
    assert_eq!(versions(&connection).await, vec![1, 999]);
    assert!(!table_exists(&connection, "tasks").await);
    assert!(
        connection
            .is_autocommit()
            .expect("o estado da conexão deveria ser legível")
    );
}

#[tokio::test]
async fn rejects_missing_first_migration_without_changing_schema() {
    let mut connection = connection().await;
    connection
        .execute_batch(
            "CREATE TABLE schema_migrations (version INTEGER PRIMARY KEY NOT NULL);
             INSERT INTO schema_migrations (version) VALUES (2);",
        )
        .await
        .expect("o histórico inconsistente deveria ser preparado");

    let error = apply(&mut connection)
        .await
        .expect_err("a lacuna deveria ser rejeitada");

    assert!(matches!(
        error,
        MigrationError::InvalidHistory { applied, known }
            if applied == [2] && known == [1, 2, 3]
    ));
    assert_eq!(versions(&connection).await, vec![2]);
    assert!(!table_exists(&connection, "lists").await);
    assert!(!table_exists(&connection, "tasks").await);
}
