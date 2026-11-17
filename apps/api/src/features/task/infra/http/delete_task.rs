use axum::{extract::State, http::StatusCode};

use crate::{
    app_state::AppState,
    features::task::domain::task_id::TaskId,
    infra::http::{
        error::{ApiError, ErrorResponse},
        path::ApiPath,
    },
};

#[utoipa::path(
    delete,
    path = "/tasks/{id}",
    operation_id = "deleteTask",
    tag = "tasks",
    params(("id" = String, Path, format = "uuid", description = "UUID da tarefa")),
    responses(
        (status = 204, description = "Tarefa excluída"),
        (status = 400, description = "Host ou ID inválido", body = ErrorResponse),
        (status = 403, description = "Host não permitido", body = ErrorResponse),
        (status = 404, description = "Tarefa não encontrada", body = ErrorResponse),
        (status = 503, description = "API sobrecarregada ou banco temporariamente ocupado", body = ErrorResponse),
        (status = 500, description = "Erro de persistência", body = ErrorResponse)
    )
)]
pub async fn delete_task(
    State(state): State<AppState>,
    ApiPath(id): ApiPath<TaskId>,
) -> Result<StatusCode, ApiError> {
    let deleted = state.tasks.delete.execute(id).await?;

    if !deleted {
        return Err(ApiError::NotFound("tarefa não encontrada".to_string()));
    }

    Ok(StatusCode::NO_CONTENT)
}
