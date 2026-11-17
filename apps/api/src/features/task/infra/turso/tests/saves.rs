use super::support::save_and_check_description;
use super::support::test_database;
use crate::features::list::{
    app::interfaces::list_repository::ListRepository, domain::list_id::ListId,
    infra::turso::turso_list_repository::TursoListRepository,
};
use crate::features::task::{
    app::{
        interfaces::task_repository::{SaveTaskOutcome, TaskRepository, TaskRepositoryError},
        usecases::create_task::{CreateTask, CreateTaskCommand, CreateTaskError},
    },
    domain::{task::Task, task_id::TaskId, task_name::TaskName},
    infra::turso::turso_task_repository::TursoTaskRepository,
};
use crate::infra::turso::database::connect;

#[tokio::test]
async fn saving_duplicate_task_remains_a_constraint_error() {
    let (database, task) = save_and_check_description(Some("Descrição original")).await;
    let repository = TursoTaskRepository::new(database);

    assert!(matches!(
        repository.save(&task).await,
        Err(TaskRepositoryError::ConstraintViolation(_))
    ));

    let tasks = repository
        .find_by_list(task.list_id, Default::default())
        .await
        .expect("a consulta deveria funcionar")
        .expect("a lista deveria existir");
    assert_eq!(tasks.len(), 1);
    assert_eq!(tasks[0].description, task.description);
}

#[tokio::test]
async fn creating_task_after_list_deletion_returns_list_not_found() {
    let (database, task) = save_and_check_description(None).await;
    let lists = TursoListRepository::new(database.clone());
    let usecase = CreateTask::new(TursoTaskRepository::new(database.clone()));

    assert!(
        lists
            .delete(task.list_id)
            .await
            .expect("a lista deveria ser excluída")
    );

    let result = usecase
        .execute(CreateTaskCommand {
            list_id: task.list_id,
            name: TaskName::try_from("Nova tarefa".to_string()).expect("o nome deveria ser válido"),
            description: None,
        })
        .await;

    assert!(matches!(result, Err(CreateTaskError::ListNotFound)));
    let tasks = TursoTaskRepository::new(database)
        .find_by_list(task.list_id, Default::default())
        .await
        .expect("a consulta deveria funcionar");
    assert!(tasks.is_none());
}

#[tokio::test]
async fn foreign_key_still_rejects_direct_insert_without_list() {
    let database = test_database().await;
    let connection = connect(database.raw())
        .await
        .expect("a conexão deveria abrir");

    let result = connection
        .execute(
            "INSERT INTO tasks (id, list_id, name) VALUES (?1, ?2, ?3)",
            turso::params![
                TaskId::new().to_string(),
                ListId::new().to_string(),
                "Estudar"
            ],
        )
        .await;

    assert!(matches!(result, Err(turso::Error::Constraint(_))));
}

#[tokio::test]
async fn saves_task_with_description() {
    save_and_check_description(Some("Ler sobre ownership\nFazer exercícios")).await;
}

#[tokio::test]
async fn saves_task_without_description() {
    save_and_check_description(None).await;
}

#[tokio::test]
async fn save_reports_missing_list_without_inserting_task() {
    let database = test_database().await;
    let repository = TursoTaskRepository::new(database);
    let task = Task {
        id: TaskId::new(),
        list_id: ListId::new(),
        name: TaskName::try_from("Estudar".to_string()).expect("o nome deveria ser válido"),
        description: None,
    };
    assert_eq!(
        repository
            .save(&task)
            .await
            .expect("a gravação condicional deveria funcionar"),
        SaveTaskOutcome::ListNotFound
    );
    assert!(
        repository
            .find_by_list(task.list_id, Default::default())
            .await
            .expect("a consulta deveria funcionar")
            .is_none()
    );
}

#[tokio::test]
async fn usecase_rejects_missing_list() {
    let database = test_database().await;
    let usecase = CreateTask::new(TursoTaskRepository::new(database));
    let result = usecase
        .execute(CreateTaskCommand {
            list_id: ListId::new(),
            name: TaskName::try_from("Estudar".to_string()).expect("o nome deveria ser válido"),
            description: None,
        })
        .await;
    assert!(matches!(result, Err(CreateTaskError::ListNotFound)));
}
