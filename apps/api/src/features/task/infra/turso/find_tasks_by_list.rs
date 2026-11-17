use super::task_row::task_from_row;
use crate::features::list::domain::list_id::ListId;
use crate::features::task::{
    app::interfaces::task_repository::TaskRepositoryError, domain::task::Task,
};
use crate::infra::turso::pool::DatabasePool;
use crate::shared::pagination::Pagination;
use turso::Value;

pub(super) const SQL: &str =
    "SELECT tasks_page.id, tasks_page.list_id, tasks_page.name, tasks_page.description
             FROM lists
             LEFT JOIN (
                 SELECT id, list_id, name, description FROM tasks
                 WHERE list_id = ?1
                 ORDER BY name, id LIMIT ?2 OFFSET ?3
             ) AS tasks_page ON tasks_page.list_id = lists.id
             WHERE lists.id = ?1
             ORDER BY tasks_page.name, tasks_page.id";

pub(super) async fn find_tasks_by_list(
    pool: &DatabasePool,
    list_id: ListId,
    pagination: Pagination,
) -> Result<Option<Vec<Task>>, TaskRepositoryError> {
    let connection = pool.get().await?;
    let mut rows = connection
        .query(
            SQL,
            turso::params![
                list_id.to_string(),
                pagination.fetch_limit(),
                pagination.offset()
            ],
        )
        .await?;
    let Some(row) = rows.next().await? else {
        return Ok(None);
    };

    // O LEFT JOIN mantém uma linha para a lista mesmo quando ela não tem tarefas.
    if matches!(row.get_value(0)?, Value::Null) {
        return Ok(Some(Vec::new()));
    }

    let mut tasks = vec![task_from_row(&row)?];

    while let Some(row) = rows.next().await? {
        tasks.push(task_from_row(&row)?);
    }

    Ok(Some(tasks))
}
