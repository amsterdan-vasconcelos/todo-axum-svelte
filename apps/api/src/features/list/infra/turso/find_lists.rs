use super::list_row::list_from_row;
use crate::features::list::{
    app::interfaces::list_repository::ListRepositoryError, domain::list::List,
};
use crate::infra::turso::pool::DatabasePool;
use crate::shared::pagination::Pagination;

pub(super) const SQL: &str = "SELECT id, name FROM lists ORDER BY name, id LIMIT ?1 OFFSET ?2";

pub(super) async fn find_lists(
    pool: &DatabasePool,
    pagination: Pagination,
) -> Result<Vec<List>, ListRepositoryError> {
    let connection = pool.get().await?;
    let mut rows = connection
        .query(
            SQL,
            turso::params![pagination.fetch_limit(), pagination.offset()],
        )
        .await?;
    let mut lists = Vec::new();

    while let Some(row) = rows.next().await? {
        lists.push(list_from_row(&row)?);
    }

    Ok(lists)
}
