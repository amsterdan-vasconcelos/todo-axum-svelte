use super::{
    delete_list::delete_list, find_list::find_list, find_lists::find_lists, save_list::save_list,
    update_list::update_list,
};
use crate::features::list::{
    app::interfaces::list_repository::{ListRepository, ListRepositoryError},
    domain::{list::List, list_id::ListId, list_name::ListName},
};
use crate::infra::turso::pool::DatabasePool;
use crate::shared::pagination::Pagination;

pub struct TursoListRepository {
    pool: DatabasePool,
}

impl TursoListRepository {
    pub fn new(pool: DatabasePool) -> Self {
        Self { pool }
    }
}

impl ListRepository for TursoListRepository {
    async fn save(&self, list: &List) -> Result<(), ListRepositoryError> {
        save_list(&self.pool, list).await
    }

    async fn find_all(&self, pagination: Pagination) -> Result<Vec<List>, ListRepositoryError> {
        find_lists(&self.pool, pagination).await
    }

    async fn find_by_id(&self, id: ListId) -> Result<Option<List>, ListRepositoryError> {
        find_list(&self.pool, id).await
    }

    async fn update_name(&self, id: ListId, name: &ListName) -> Result<bool, ListRepositoryError> {
        update_list(&self.pool, id, name).await
    }

    async fn delete(&self, id: ListId) -> Result<bool, ListRepositoryError> {
        delete_list(&self.pool, id).await
    }
}
