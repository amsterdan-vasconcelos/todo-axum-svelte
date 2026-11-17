use super::support::save_and_check_description;
use super::support::test_database;
use crate::features::task::app::usecases::update_task::{UpdateTask, UpdateTaskCommand};
use crate::features::task::{
    app::interfaces::task_repository::TaskRepository,
    domain::{task_id::TaskId, task_name::TaskName},
    infra::turso::turso_task_repository::TursoTaskRepository,
};

async fn check_update(description: Option<&str>) {
    let (database, original) = save_and_check_description(Some("Descrição anterior")).await;
    let usecase = UpdateTask::new(TursoTaskRepository::new(database.clone()));
    let updated = usecase
        .execute(
            original.id,
            UpdateTaskCommand {
                name: TaskName::try_from("Revisar Rust".to_string())
                    .expect("o novo nome deveria ser válido"),
                description: description.map(|text| {
                    text.to_string()
                        .try_into()
                        .expect("a descrição deveria ser válida")
                }),
            },
        )
        .await
        .expect("a atualização deveria funcionar")
        .expect("a tarefa deveria existir");

    assert_eq!(updated.id, original.id);
    assert_eq!(updated.list_id, original.list_id);
    assert_eq!(updated.name.as_str(), "Revisar Rust");
    assert_eq!(
        updated.description.as_ref().map(|value| value.as_str()),
        description
    );

    let repository = TursoTaskRepository::new(database);
    let saved = repository
        .find_by_list(original.list_id, Default::default())
        .await
        .expect("a consulta deveria funcionar")
        .expect("a lista deveria existir");
    assert_eq!(saved[0].name, updated.name);
    assert_eq!(saved[0].description, updated.description);
}

#[tokio::test]
async fn updates_name_and_description() {
    check_update(Some("Nova descrição")).await;
}

#[tokio::test]
async fn removes_description() {
    check_update(None).await;
}

#[tokio::test]
async fn missing_task_returns_none() {
    let database = test_database().await;
    let usecase = UpdateTask::new(TursoTaskRepository::new(database));
    let updated = usecase
        .execute(
            TaskId::new(),
            UpdateTaskCommand {
                name: TaskName::try_from("Nome".to_string()).expect("o nome deveria ser válido"),
                description: None,
            },
        )
        .await
        .expect("a atualização de ID inexistente deveria retornar sem erro");
    assert!(updated.is_none());
}
