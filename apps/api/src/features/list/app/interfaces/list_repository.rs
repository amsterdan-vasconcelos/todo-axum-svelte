use crate::shared::pagination::Pagination;
use thiserror::Error;

use crate::features::list::domain::{list::List, list_id::ListId, list_name::ListName};

#[derive(Debug, Error)]
pub enum ListRepositoryError {
    #[error("o repositório de listas está temporariamente ocupado")]
    Busy(#[source] Box<dyn std::error::Error + Send + Sync>),

    #[error("uma restrição de persistência foi violada")]
    ConstraintViolation(#[source] Box<dyn std::error::Error + Send + Sync>),

    #[error("não foi possível acessar o repositório de listas")]
    Persistence(#[source] Box<dyn std::error::Error + Send + Sync>),
}

pub trait ListRepository {
    async fn save(&self, list: &List) -> Result<(), ListRepositoryError>;

    /// Retorna até limit + 1 registros para detectar a existência de outra página.
    async fn find_all(&self, pagination: Pagination) -> Result<Vec<List>, ListRepositoryError>;

    async fn find_by_id(&self, id: ListId) -> Result<Option<List>, ListRepositoryError>;

    async fn update_name(&self, id: ListId, name: &ListName) -> Result<bool, ListRepositoryError>;

    async fn delete(&self, id: ListId) -> Result<bool, ListRepositoryError>;
}
