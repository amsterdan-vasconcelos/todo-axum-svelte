use turso::Row;

use crate::features::list::{
    app::interfaces::list_repository::ListRepositoryError,
    domain::{list::List, list_id::ListId, list_name::ListName},
};

pub(super) fn list_from_row(row: &Row) -> Result<List, ListRepositoryError> {
    let id: String = row.get(0)?;
    let name: String = row.get(1)?;
    let id: ListId = id
        .parse()
        .map_err(|error| ListRepositoryError::Persistence(Box::new(error)))?;
    let name = ListName::try_from(name)
        .map_err(|error| ListRepositoryError::Persistence(Box::new(error)))?;

    Ok(List { id, name })
}
