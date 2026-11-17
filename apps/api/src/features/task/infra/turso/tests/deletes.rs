use super::support::save_and_check_description;
use super::support::test_database;
use crate::features::list::{
    app::interfaces::list_repository::ListRepository,
    infra::turso::turso_list_repository::TursoListRepository,
};
use crate::features::task::app::usecases::delete_task::DeleteTask;
use crate::features::task::{
    app::interfaces::task_repository::TaskRepository,
    domain::{task::Task, task_id::TaskId, task_name::TaskName},
    infra::turso::turso_task_repository::TursoTaskRepository,
};

#[tokio::test]
async fn deletes_only_requested_task_and_keeps_list() {
    let (database, first) = save_and_check_description(None).await;
    let repository = TursoTaskRepository::new(database.clone());
    let second = Task {
        id: TaskId::new(),
        list_id: first.list_id,
        name: TaskName::try_from("Outra tarefa".to_string()).expect("o nome deveria ser válido"),
        description: None,
    };
    repository
        .save(&second)
        .await
        .expect("a outra tarefa deveria ser salva");

    let usecase = DeleteTask::new(repository);
    assert!(
        usecase
            .execute(first.id)
            .await
            .expect("a exclusão deveria funcionar")
    );

    let repository = TursoTaskRepository::new(database.clone());
    let remaining = repository
        .find_by_list(first.list_id, Default::default())
        .await
        .expect("a consulta deveria funcionar")
        .expect("a lista deveria existir");
    assert_eq!(remaining.len(), 1);
    assert_eq!(remaining[0].id, second.id);

    let lists = TursoListRepository::new(database);
    assert!(
        lists
            .find_by_id(first.list_id)
            .await
            .expect("a consulta da lista deveria funcionar")
            .is_some()
    );
}

#[tokio::test]
async fn missing_task_returns_false() {
    let database = test_database().await;
    let usecase = DeleteTask::new(TursoTaskRepository::new(database));
    assert!(
        !usecase
            .execute(TaskId::new())
            .await
            .expect("a exclusão de ID inexistente deveria retornar sem erro")
    );
}

#[tokio::test]
async fn deleting_list_cascades_to_tasks() {
    let (database, task) = save_and_check_description(None).await;
    let connection = database.raw().connect().expect("a conexão deveria abrir");
    let lists = TursoListRepository::new(database.clone());
    assert!(
        lists
            .delete(task.list_id)
            .await
            .expect("a lista deveria ser excluída")
    );
    let mut rows = connection
        .query("SELECT id FROM tasks", ())
        .await
        .expect("a consulta deveria funcionar");
    assert!(
        rows.next()
            .await
            .expect("a leitura deveria funcionar")
            .is_none()
    );
}
