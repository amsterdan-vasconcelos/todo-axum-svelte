use crate::shared::pagination::{Page, Pagination};
use thiserror::Error;

use crate::features::{
    list::domain::list_id::ListId,
    task::{
        app::interfaces::task_repository::{TaskRepository, TaskRepositoryError},
        domain::task::Task,
    },
};

#[derive(Debug, Error)]
pub enum ListTasksError {
    #[error("lista não encontrada")]
    ListNotFound,

    #[error(transparent)]
    TaskRepository(#[from] TaskRepositoryError),
}

pub struct ListTasks<R> {
    repository: R,
}

impl<R: TaskRepository> ListTasks<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &self,
        list_id: ListId,
        pagination: Pagination,
    ) -> Result<Page<Task>, ListTasksError> {
        let items = self
            .repository
            .find_by_list(list_id, pagination)
            .await?
            .ok_or(ListTasksError::ListNotFound)?;
        Ok(Page::from_fetched(items, pagination))
    }
}
