use crate::features::list::{
    app::interfaces::list_repository::ListRepositoryError,
    domain::{list_id::ListId, list_name::ListName},
};
use crate::infra::turso::pool::DatabasePool;

pub(super) async fn update_list(
    pool: &DatabasePool,
    id: ListId,
    name: &ListName,
) -> Result<bool, ListRepositoryError> {
    let connection = pool.get().await?;
    let id = id.to_string();
    let affected = connection
        .execute(
            "UPDATE lists SET name = ?1 WHERE id = ?2",
            [name.as_str(), id.as_str()],
        )
        .await?;

    Ok(affected > 0)
}
