use super::*;

async fn index_names(connection: &Connection) -> Vec<String> {
    let mut rows = connection
        .query(
            "SELECT name FROM sqlite_schema WHERE type = 'index' AND sql IS NOT NULL ORDER BY name",
            (),
        )
        .await
        .expect("os índices deveriam ser consultados");
    let mut names = Vec::new();
    while let Some(row) = rows.next().await.expect("a linha deveria ser legível") {
        names.push(row.get(0).expect("o nome deveria ser texto"));
    }
    names
}

#[tokio::test]
async fn upgrades_populated_database_and_replaces_redundant_index() {
    let mut connection = connection().await;
    apply_migrations(&mut connection, &MIGRATIONS[..2])
        .await
        .expect("a estrutura anterior deveria ser criada");
    connection.execute_batch(
        "INSERT INTO lists (id, name) VALUES ('list-id', 'Escola');
         INSERT INTO tasks (id, list_id, name, description) VALUES ('task-id', 'list-id', 'Estudar', 'Rust');"
    ).await.expect("os dados anteriores deveriam ser criados");
    assert_eq!(index_names(&connection).await, ["tasks_list_id_idx"]);

    apply(&mut connection)
        .await
        .expect("a nova migration deveria funcionar");
    apply(&mut connection)
        .await
        .expect("reaplicar as migrations deveria funcionar");
    assert_eq!(versions(&connection).await, [1, 2, 3]);
    assert_eq!(
        index_names(&connection).await,
        ["lists_name_id_idx", "tasks_list_name_id_idx"]
    );
    let mut rows = connection.query(
        "SELECT lists.name, tasks.name, tasks.description FROM lists JOIN tasks ON tasks.list_id = lists.id WHERE tasks.id = 'task-id'", ()
    ).await.expect("os dados preservados deveriam ser consultados");
    let row = rows
        .next()
        .await
        .expect("a linha deveria ser legível")
        .expect("os dados deveriam permanecer");
    assert_eq!(
        row.get::<String>(0)
            .expect("o nome da lista deveria existir"),
        "Escola"
    );
    assert_eq!(
        row.get::<String>(1)
            .expect("o nome da tarefa deveria existir"),
        "Estudar"
    );
    assert_eq!(
        row.get::<String>(2).expect("a descrição deveria existir"),
        "Rust"
    );
}
