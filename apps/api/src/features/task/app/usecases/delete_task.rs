use crate::features::task::{
    app::interfaces::task_repository::{TaskRepository, TaskRepositoryError},
    domain::task_id::TaskId,
};

pub struct DeleteTask<R> {
    repository: R,
}

impl<R: TaskRepository> DeleteTask<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, id: TaskId) -> Result<bool, TaskRepositoryError> {
        self.repository.delete(id).await
    }
}
