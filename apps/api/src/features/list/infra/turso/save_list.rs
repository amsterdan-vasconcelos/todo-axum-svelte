use crate::features::list::{
    app::interfaces::list_repository::ListRepositoryError, domain::list::List,
};
use crate::infra::turso::pool::DatabasePool;

pub(super) async fn save_list(pool: &DatabasePool, list: &List) -> Result<(), ListRepositoryError> {
    let connection = pool.get().await?;

    let id = list.id.to_string();
    let name = list.name.as_str();

    connection
        .execute(
            "INSERT INTO lists (id, name) VALUES (?1, ?2)",
            [id.as_str(), name],
        )
        .await?;

    Ok(())
}
