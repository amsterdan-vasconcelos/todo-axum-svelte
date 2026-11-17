use crate::features::list::{
    app::interfaces::list_repository::ListRepository,
    domain::{list::List, list_id::ListId, list_name::ListName},
    infra::turso::turso_list_repository::TursoListRepository,
};
use crate::features::task::{
    app::usecases::create_task::{CreateTask, CreateTaskCommand},
    domain::{task::Task, task_name::TaskName},
    infra::turso::turso_task_repository::TursoTaskRepository,
};
use crate::infra::turso::database::open_database;
use crate::infra::turso::pool::DatabasePool;

pub(super) async fn test_database() -> DatabasePool {
    open_database(":memory:")
        .await
        .expect("o banco em memória deveria abrir")
}

pub(super) async fn save_and_check_description(description: Option<&str>) -> (DatabasePool, Task) {
    let database = test_database().await;
    let lists = TursoListRepository::new(database.clone());
    let list = List {
        id: ListId::new(),
        name: ListName::try_from("Escola".to_string()).expect("o nome deveria ser válido"),
    };
    lists.save(&list).await.expect("a lista deveria ser salva");
    let tasks = TursoTaskRepository::new(database.clone());
    let task = CreateTask::new(tasks)
        .execute(CreateTaskCommand {
            list_id: list.id,
            name: TaskName::try_from("Estudar Rust".to_string())
                .expect("o nome deveria ser válido"),
            description: description.map(|text| {
                text.to_string()
                    .try_into()
                    .expect("a descrição deveria ser válida")
            }),
        })
        .await
        .expect("a tarefa deveria ser criada");

    let connection = database.raw().connect().expect("a conexão deveria abrir");
    let mut rows = connection
        .query(
            "SELECT name, list_id, description FROM tasks WHERE id = ?1",
            [task.id.to_string()],
        )
        .await
        .expect("a consulta deveria funcionar");
    let row = rows
        .next()
        .await
        .expect("a leitura deveria funcionar")
        .expect("a tarefa deveria existir");
    assert_eq!(
        row.get::<String>(0).expect("o nome deveria ser texto"),
        "Estudar Rust"
    );
    assert_eq!(
        row.get::<String>(1).expect("o ID deveria ser texto"),
        list.id.to_string()
    );
    let saved = row.get_value(2).expect("a descrição deveria ser legível");
    match description {
        Some(text) => assert_eq!(saved.as_text().map(String::as_str), Some(text)),
        None => assert!(matches!(saved, turso::Value::Null)),
    }
    drop(rows);

    (database, task)
}
