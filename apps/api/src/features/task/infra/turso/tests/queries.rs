use super::support::save_and_check_description;
use super::support::test_database;
use crate::features::list::{
    app::interfaces::list_repository::ListRepository,
    domain::{list::List, list_id::ListId, list_name::ListName},
    infra::turso::turso_list_repository::TursoListRepository,
};
use crate::features::task::app::usecases::list_tasks::{ListTasks, ListTasksError};
use crate::features::task::domain::task_description::{TaskDescription, TaskDescriptionError};
use crate::features::task::{
    app::interfaces::task_repository::{TaskRepository, TaskRepositoryError},
    domain::{task::Task, task_id::TaskId, task_name::TaskName},
    infra::turso::turso_task_repository::TursoTaskRepository,
};

async fn check_description_roundtrip(description: Option<&str>) {
    let (database, saved) = save_and_check_description(description).await;
    let repository = TursoTaskRepository::new(database);
    let tasks = repository
        .find_by_list(saved.list_id, Default::default())
        .await
        .expect("a consulta deveria funcionar")
        .expect("a lista deveria existir");

    assert_eq!(tasks.len(), 1);
    assert_eq!(tasks[0].id, saved.id);
    assert_eq!(tasks[0].name, saved.name);
    assert_eq!(tasks[0].description, saved.description);
}

#[tokio::test]
async fn reads_description() {
    check_description_roundtrip(Some("Descrição\ncom duas linhas")).await;
}

#[tokio::test]
async fn reads_absent_description() {
    check_description_roundtrip(None).await;
}

#[tokio::test]
async fn excludes_tasks_from_other_lists() {
    let (database, first) = save_and_check_description(None).await;
    let lists = TursoListRepository::new(database.clone());
    let other = List {
        id: ListId::new(),
        name: ListName::try_from("Compras".to_string()).expect("o nome deveria ser válido"),
    };
    lists
        .save(&other)
        .await
        .expect("a outra lista deveria ser salva");
    let tasks = TursoTaskRepository::new(database);
    tasks
        .save(&Task {
            id: TaskId::new(),
            list_id: other.id,
            name: TaskName::try_from("Comprar pão".to_string()).expect("o nome deveria ser válido"),
            description: None,
        })
        .await
        .expect("a outra tarefa deveria ser salva");

    let found = tasks
        .find_by_list(first.list_id, Default::default())
        .await
        .expect("a consulta deveria funcionar")
        .expect("a lista deveria existir");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].id, first.id);
}

#[tokio::test]
async fn existing_list_without_tasks_returns_empty() {
    let database = test_database().await;
    let lists = TursoListRepository::new(database.clone());
    let list = List {
        id: ListId::new(),
        name: ListName::try_from("Escola".to_string()).expect("o nome deveria ser válido"),
    };
    lists.save(&list).await.expect("a lista deveria ser salva");
    let repository = TursoTaskRepository::new(database.clone());
    let found = repository
        .find_by_list(list.id, Default::default())
        .await
        .expect("a consulta deveria funcionar")
        .expect("a lista vazia deveria existir");
    assert!(found.is_empty());
    let usecase = ListTasks::new(TursoTaskRepository::new(database));
    assert!(
        usecase
            .execute(list.id, Default::default())
            .await
            .expect("a listagem deveria funcionar")
            .items
            .is_empty()
    );
}

#[tokio::test]
async fn missing_list_returns_not_found() {
    let database = test_database().await;
    let id = ListId::new();
    let repository = TursoTaskRepository::new(database.clone());
    assert!(
        repository
            .find_by_list(id, Default::default())
            .await
            .expect("a consulta deveria funcionar")
            .is_none()
    );
    let usecase = ListTasks::new(TursoTaskRepository::new(database));
    assert!(matches!(
        usecase.execute(id, Default::default()).await,
        Err(ListTasksError::ListNotFound)
    ));
}

#[tokio::test]
async fn reads_all_tasks_in_name_order() {
    let (database, original) = save_and_check_description(None).await;
    let repository = TursoTaskRepository::new(database);
    for name in ["Zoologia", "Álgebra", "Anatomia"] {
        repository
            .save(&Task {
                id: TaskId::new(),
                list_id: original.list_id,
                name: TaskName::try_from(name.to_string()).expect("o nome deveria ser válido"),
                description: None,
            })
            .await
            .expect("a tarefa deveria ser salva");
    }

    let found = repository
        .find_by_list(original.list_id, Default::default())
        .await
        .expect("a consulta deveria funcionar")
        .expect("a lista deveria existir");
    let names: Vec<_> = found.iter().map(|task| task.name.as_str()).collect();
    assert_eq!(names, ["Anatomia", "Estudar Rust", "Zoologia", "Álgebra"]);
}

#[tokio::test]
async fn deleted_list_returns_none_instead_of_empty_tasks() {
    let (database, original) = save_and_check_description(None).await;
    let lists = TursoListRepository::new(database.clone());
    assert!(
        lists
            .delete(original.list_id)
            .await
            .expect("a lista deveria ser excluída")
    );

    let repository = TursoTaskRepository::new(database);
    assert!(
        repository
            .find_by_list(original.list_id, Default::default())
            .await
            .expect("a consulta deveria funcionar")
            .is_none()
    );
}

#[tokio::test]
async fn rejects_stored_description_above_domain_limit() {
    let (database, task) = save_and_check_description(None).await;
    database
        .raw()
        .connect()
        .expect("a conexão deveria abrir")
        .execute(
            "UPDATE tasks SET description = ?1 WHERE id = ?2",
            turso::params![
                "a".repeat(TaskDescription::MAX_LENGTH + 1),
                task.id.to_string()
            ],
        )
        .await
        .expect("o registro inválido de teste deveria ser preparado");

    let error = TursoTaskRepository::new(database)
        .find_by_list(task.list_id, Default::default())
        .await
        .expect_err("a descrição inválida deveria impedir a reconstrução da tarefa");
    assert!(matches!(&error, TaskRepositoryError::Persistence(_)));
    let source = std::error::Error::source(&error).expect("a causa deveria ser preservada");
    assert!(source.downcast_ref::<TaskDescriptionError>().is_some());
}
