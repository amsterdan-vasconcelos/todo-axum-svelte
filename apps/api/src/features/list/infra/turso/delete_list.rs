use crate::features::list::{
    app::interfaces::list_repository::ListRepositoryError, domain::list_id::ListId,
};
use crate::infra::turso::pool::DatabasePool;

pub(super) async fn delete_list(
    pool: &DatabasePool,
    id: ListId,
) -> Result<bool, ListRepositoryError> {
    let connection = pool.get().await?;
    let id = id.to_string();
    let affected = connection
        .execute("DELETE FROM lists WHERE id = ?1", [id.as_str()])
        .await?;

    Ok(affected > 0)
}
