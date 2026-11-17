use crate::{
    features::task::{
        app::{
            interfaces::task_repository::TaskRepositoryError,
            usecases::{create_task::CreateTaskError, list_tasks::ListTasksError},
        },
        domain::{task_description::TaskDescriptionError, task_name::TaskNameError},
    },
    infra::http::error::ApiError,
};

impl From<TaskDescriptionError> for ApiError {
    fn from(error: TaskDescriptionError) -> Self {
        Self::BadRequest(error.to_string())
    }
}

impl From<TaskNameError> for ApiError {
    fn from(error: TaskNameError) -> Self {
        Self::BadRequest(error.to_string())
    }
}

impl From<TaskRepositoryError> for ApiError {
    fn from(error: TaskRepositoryError) -> Self {
        match error {
            TaskRepositoryError::Busy(_) => Self::ServiceUnavailable(Box::new(error)),
            error => Self::Internal(Box::new(error)),
        }
    }
}

impl From<CreateTaskError> for ApiError {
    fn from(error: CreateTaskError) -> Self {
        match error {
            CreateTaskError::ListNotFound => Self::NotFound("lista não encontrada".to_string()),
            CreateTaskError::TaskRepository(error) => error.into(),
        }
    }
}

impl From<ListTasksError> for ApiError {
    fn from(error: ListTasksError) -> Self {
        match error {
            ListTasksError::ListNotFound => Self::NotFound("lista não encontrada".to_string()),
            ListTasksError::TaskRepository(error) => error.into(),
        }
    }
}
