use super::support::test_database;
use crate::features::list::{
    app::interfaces::list_repository::ListRepository,
    domain::{list::List, list_id::ListId, list_name::ListName},
    infra::turso::turso_list_repository::TursoListRepository,
};
#[tokio::test]
async fn updates_list_name() {
    let database = test_database().await;
    let connection = database.raw().connect().expect("a conexão deveria abrir");
    let repository = TursoListRepository::new(database);
    let list = List {
        id: ListId::new(),
        name: ListName::try_from("Compras".to_string()).expect("o nome inicial deveria ser válido"),
    };
    repository
        .save(&list)
        .await
        .expect("a lista deveria ser salva");

    let name = ListName::try_from("Escola".to_string()).expect("o novo nome deveria ser válido");
    assert!(
        repository
            .update_name(list.id, &name)
            .await
            .expect("a atualização deveria funcionar")
    );
    let mut rows = connection
        .query("SELECT name FROM lists", ())
        .await
        .expect("a consulta do nome atualizado deveria funcionar");
    let row = rows
        .next()
        .await
        .expect("a leitura da linha deveria funcionar")
        .expect("a lista atualizada deveria existir");
    let name: String = row.get(0).expect("a coluna de nome deveria conter texto");
    assert_eq!(name, "Escola");
}

#[tokio::test]
async fn update_returns_false_for_missing_id() {
    let database = test_database().await;
    let repository = TursoListRepository::new(database);
    let name =
        ListName::try_from("Escola".to_string()).expect("o nome de teste deveria ser válido");
    assert!(
        !repository
            .update_name(ListId::new(), &name)
            .await
            .expect("a atualização por ID inexistente deveria retornar sem erro")
    );
}
