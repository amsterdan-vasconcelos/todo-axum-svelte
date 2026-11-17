use crate::features::task::{
    app::interfaces::task_repository::{TaskRepository, TaskRepositoryError},
    domain::{task::Task, task_description::TaskDescription, task_id::TaskId, task_name::TaskName},
};

pub struct UpdateTaskCommand {
    pub name: TaskName,
    pub description: Option<TaskDescription>,
}

pub struct UpdateTask<R> {
    repository: R,
}

impl<R: TaskRepository> UpdateTask<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &self,
        id: TaskId,
        command: UpdateTaskCommand,
    ) -> Result<Option<Task>, TaskRepositoryError> {
        self.repository
            .update(id, &command.name, command.description.as_ref())
            .await
    }
}
