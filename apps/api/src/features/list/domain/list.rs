use super::{list_id::ListId, list_name::ListName};

#[derive(Debug, Clone)]
pub struct List {
    pub id: ListId,
    pub name: ListName,
}
