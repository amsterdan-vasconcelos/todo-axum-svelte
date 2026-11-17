use super::list_row::list_from_row;
use crate::features::list::{
    app::interfaces::list_repository::ListRepositoryError,
    domain::{list::List, list_id::ListId},
};
use crate::infra::turso::pool::DatabasePool;

pub(super) async fn find_list(
    pool: &DatabasePool,
    id: ListId,
) -> Result<Option<List>, ListRepositoryError> {
    let connection = pool.get().await?;
    let id_string = id.to_string();
    let mut rows = connection
        .query(
            "SELECT id, name FROM lists WHERE id = ?1",
            [id_string.as_str()],
        )
        .await?;

    let Some(row) = rows.next().await? else {
        return Ok(None);
    };

    Ok(Some(list_from_row(&row)?))
}
