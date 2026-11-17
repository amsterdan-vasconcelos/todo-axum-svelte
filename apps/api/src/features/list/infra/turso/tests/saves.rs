use super::support::test_database;
use crate::features::list::{
    app::interfaces::list_repository::{ListRepository, ListRepositoryError},
    domain::{list::List, list_id::ListId, list_name::ListName},
    infra::turso::turso_list_repository::TursoListRepository,
};
#[tokio::test]
async fn saves_a_list_in_turso() {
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

    let mut rows = connection
        .query("SELECT id, name FROM lists", ())
        .await
        .expect("a consulta SQL deveria funcionar");

    let row = rows
        .next()
        .await
        .expect("a leitura da linha deveria funcionar")
        .expect("a lista salva deveria existir");
    let saved_id: String = row.get(0).expect("a coluna de ID deveria conter texto");
    let saved_name: String = row.get(1).expect("a coluna de nome deveria conter texto");

    assert_eq!(saved_id, list.id.to_string());
    assert_eq!(saved_name, "Compras");
    assert!(
        rows.next()
            .await
            .expect("a leitura da próxima linha deveria funcionar")
            .is_none()
    );
}

#[tokio::test]
async fn rejects_a_duplicate_list_id() {
    let database = test_database().await;
    let repository = TursoListRepository::new(database);
    let list = List {
        id: ListId::new(),
        name: ListName::try_from("Compras".to_string())
            .expect("o nome de teste deveria ser válido"),
    };

    repository
        .save(&list)
        .await
        .expect("a primeira gravação deveria funcionar");
    let result = repository.save(&list).await;

    assert!(matches!(
        result,
        Err(ListRepositoryError::ConstraintViolation(_))
    ));
}
