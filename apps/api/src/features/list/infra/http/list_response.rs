use serde::Serialize;

use crate::features::list::domain::list::List;

#[derive(Serialize, utoipa::ToSchema)]
pub struct ListResponse {
    #[schema(format = "uuid")]
    id: String,
    #[schema(max_length = 100)]
    name: String,
}

impl From<List> for ListResponse {
    fn from(list: List) -> Self {
        Self {
            id: list.id.to_string(),
            name: list.name.into_inner(),
        }
    }
}
