use thiserror::Error;

use crate::features::{
    list::domain::list_id::ListId,
    task::{
        app::interfaces::task_repository::{SaveTaskOutcome, TaskRepository, TaskRepositoryError},
        domain::{
            task::Task, task_description::TaskDescription, task_id::TaskId, task_name::TaskName,
        },
    },
};

pub struct CreateTaskCommand {
    pub list_id: ListId,
    pub name: TaskName,
    pub description: Option<TaskDescription>,
}

#[derive(Debug, Error)]
pub enum CreateTaskError {
    #[error("lista não encontrada")]
    ListNotFound,

    #[error(transparent)]
    TaskRepository(#[from] TaskRepositoryError),
}

pub struct CreateTask<R> {
    repository: R,
}

impl<R: TaskRepository> CreateTask<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, command: CreateTaskCommand) -> Result<Task, CreateTaskError> {
        let task = Task {
            id: TaskId::new(),
            list_id: command.list_id,
            name: command.name,
            description: command.description,
        };

        match self.repository.save(&task).await? {
            SaveTaskOutcome::Created => Ok(task),
            SaveTaskOutcome::ListNotFound => Err(CreateTaskError::ListNotFound),
        }
    }
}
