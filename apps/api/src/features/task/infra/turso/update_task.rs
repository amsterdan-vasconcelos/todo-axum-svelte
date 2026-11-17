use super::task_row::task_from_row;
use crate::{
    features::task::{
        app::interfaces::task_repository::TaskRepositoryError,
        domain::{
            task::Task, task_description::TaskDescription, task_id::TaskId, task_name::TaskName,
        },
    },
    infra::turso::pool::DatabasePool,
};

pub(super) async fn update_task(
    pool: &DatabasePool,
    id: TaskId,
    name: &TaskName,
    description: Option<&TaskDescription>,
) -> Result<Option<Task>, TaskRepositoryError> {
    let mut connection = pool.get().await?;
    let transaction = connection.transaction().await?;
    let description = description.map(TaskDescription::as_str);

    let updated = {
        let mut rows = transaction
            .query(
                "UPDATE tasks SET name = ?1, description = ?2 WHERE id = ?3
             RETURNING id, list_id, name, description",
                turso::params![name.as_str(), description, id.to_string()],
            )
            .await?;

        let mut task = None;
        // A chave primária limita o resultado a uma tarefa.
        while let Some(row) = rows.next().await? {
            task = Some(task_from_row(&row)?);
        }
        task
    };

    transaction.commit().await?;
    Ok(updated)
}
