use crate::features::task::domain::task::Task;
use serde::Serialize;

#[derive(Serialize, utoipa::ToSchema)]
pub struct TaskResponse {
    #[schema(format = "uuid")]
    id: String,
    #[schema(format = "uuid")]
    list_id: String,
    #[schema(max_length = 200)]
    name: String,
    #[schema(required = true, max_length = 5000)]
    description: Option<String>,
}

impl From<Task> for TaskResponse {
    fn from(task: Task) -> Self {
        Self {
            id: task.id.to_string(),
            list_id: task.list_id.to_string(),
            name: task.name.into_inner(),
            description: task.description.map(|description| description.into_inner()),
        }
    }
}
