use crate::features::task::{
    app::interfaces::task_repository::{SaveTaskOutcome, TaskRepositoryError},
    domain::task::Task,
};
use crate::infra::turso::pool::DatabasePool;

pub(super) async fn save_task(
    pool: &DatabasePool,
    task: &Task,
) -> Result<SaveTaskOutcome, TaskRepositoryError> {
    let connection = pool.get().await?;
    let description = task
        .description
        .as_ref()
        .map(|description| description.as_str());

    let inserted = connection
        .execute(
            "INSERT INTO tasks (id, list_id, name, description)
             SELECT ?1, ?2, ?3, ?4
             WHERE EXISTS (SELECT 1 FROM lists WHERE id = ?2)",
            turso::params![
                task.id.to_string(),
                task.list_id.to_string(),
                task.name.as_str(),
                description
            ],
        )
        .await?;

    if inserted == 0 {
        Ok(SaveTaskOutcome::ListNotFound)
    } else {
        Ok(SaveTaskOutcome::Created)
    }
}
