use super::support::test_database;
use crate::features::list::{
    app::interfaces::list_repository::ListRepository,
    domain::{list::List, list_id::ListId, list_name::ListName},
    infra::turso::turso_list_repository::TursoListRepository,
};
#[tokio::test]
async fn deletes_existing_list() {
    let database = test_database().await;
    let connection = database.raw().connect().expect("a conexão deveria abrir");
    let repository = TursoListRepository::new(database);
    let list = List {
        id: ListId::new(),
        name: ListName::try_from("Compras".to_string())
            .expect("o nome de teste deveria ser válido"),
    };
    repository
        .save(&list)
        .await
        .expect("a lista deveria ser salva");

    assert!(
        repository
            .delete(list.id)
            .await
            .expect("a exclusão deveria funcionar")
    );

    let mut rows = connection
        .query("SELECT id FROM lists", ())
        .await
        .expect("a consulta após exclusão deveria funcionar");
    assert!(
        rows.next()
            .await
            .expect("a leitura após exclusão deveria funcionar")
            .is_none()
    );
}

#[tokio::test]
async fn delete_returns_false_for_missing_id() {
    let database = test_database().await;
    let repository = TursoListRepository::new(database);
    assert!(
        !repository
            .delete(ListId::new())
            .await
            .expect("a exclusão por ID inexistente deveria retornar sem erro")
    );
}
