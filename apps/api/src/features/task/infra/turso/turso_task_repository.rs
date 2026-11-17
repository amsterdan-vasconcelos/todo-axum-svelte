use super::{
    delete_task::delete_task, find_tasks_by_list::find_tasks_by_list, save_task::save_task,
    update_task::update_task,
};
use crate::features::list::domain::list_id::ListId;
use crate::features::task::{
    app::interfaces::task_repository::{SaveTaskOutcome, TaskRepository, TaskRepositoryError},
    domain::{task::Task, task_description::TaskDescription, task_id::TaskId, task_name::TaskName},
};
use crate::infra::turso::pool::DatabasePool;
use crate::shared::pagination::Pagination;

pub struct TursoTaskRepository {
    pool: DatabasePool,
}

impl TursoTaskRepository {
    pub fn new(pool: DatabasePool) -> Self {
        Self { pool }
    }
}

impl TaskRepository for TursoTaskRepository {
    async fn save(&self, task: &Task) -> Result<SaveTaskOutcome, TaskRepositoryError> {
        save_task(&self.pool, task).await
    }

    async fn find_by_list(
        &self,
        list_id: ListId,
        pagination: Pagination,
    ) -> Result<Option<Vec<Task>>, TaskRepositoryError> {
        find_tasks_by_list(&self.pool, list_id, pagination).await
    }

    async fn update(
        &self,
        id: TaskId,
        name: &TaskName,
        description: Option<&TaskDescription>,
    ) -> Result<Option<Task>, TaskRepositoryError> {
        update_task(&self.pool, id, name, description).await
    }

    async fn delete(&self, id: TaskId) -> Result<bool, TaskRepositoryError> {
        delete_task(&self.pool, id).await
    }
}
