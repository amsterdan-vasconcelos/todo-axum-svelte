use crate::shared::pagination::Pagination;
use thiserror::Error;

use crate::features::list::domain::list_id::ListId;
use crate::features::task::domain::{
    task::Task, task_description::TaskDescription, task_id::TaskId, task_name::TaskName,
};

#[derive(Debug, Error)]
pub enum TaskRepositoryError {
    #[error("o repositório de tarefas está temporariamente ocupado")]
    Busy(#[source] Box<dyn std::error::Error + Send + Sync>),

    #[error("uma restrição de persistência foi violada")]
    ConstraintViolation(#[source] Box<dyn std::error::Error + Send + Sync>),

    #[error("não foi possível acessar o repositório de tarefas")]
    Persistence(#[source] Box<dyn std::error::Error + Send + Sync>),
}

#[derive(Debug, PartialEq, Eq)]
pub enum SaveTaskOutcome {
    Created,
    ListNotFound,
}

pub trait TaskRepository {
    /// Salva a tarefa somente se a lista existir no momento da gravação.
    async fn save(&self, task: &Task) -> Result<SaveTaskOutcome, TaskRepositoryError>;

    /// Consulta lista e tarefas no mesmo snapshot: None indica lista inexistente.
    /// Retorna até limit + 1 tarefas; uma página vazia de lista existente é Some(vec![]).
    async fn find_by_list(
        &self,
        list_id: ListId,
        pagination: Pagination,
    ) -> Result<Option<Vec<Task>>, TaskRepositoryError>;

    async fn update(
        &self,
        id: TaskId,
        name: &TaskName,
        description: Option<&TaskDescription>,
    ) -> Result<Option<Task>, TaskRepositoryError>;

    async fn delete(&self, id: TaskId) -> Result<bool, TaskRepositoryError>;
}
