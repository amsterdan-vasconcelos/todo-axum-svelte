use crate::{
    features::task::{
        app::interfaces::task_repository::TaskRepositoryError, domain::task_id::TaskId,
    },
    infra::turso::pool::DatabasePool,
};

pub(super) async fn delete_task(
    pool: &DatabasePool,
    id: TaskId,
) -> Result<bool, TaskRepositoryError> {
    let connection = pool.get().await?;
    let affected = connection
        .execute("DELETE FROM tasks WHERE id = ?1", [id.to_string()])
        .await?;

    Ok(affected > 0)
}
