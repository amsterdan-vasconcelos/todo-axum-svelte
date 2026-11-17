use axum::{Json, extract::State};
use serde::Deserialize;

use super::task_response::TaskResponse;
use crate::{
    app_state::AppState,
    features::task::{
        app::usecases::update_task::UpdateTaskCommand,
        domain::{task_description::TaskDescription, task_id::TaskId, task_name::TaskName},
    },
    infra::http::{
        error::{ApiError, ErrorResponse},
        json::{ApiJson, IntoCommand},
        path::ApiPath,
    },
};

#[derive(Deserialize, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
pub struct UpdateTaskRequest {
    #[schema(max_length = 200)]
    name: String,
    /// Ausente ou null remove a descrição existente.
    #[schema(max_length = 5000)]
    description: Option<String>,
}

impl IntoCommand for UpdateTaskRequest {
    type Command = UpdateTaskCommand;

    fn into_command(self) -> Result<Self::Command, ApiError> {
        Ok(UpdateTaskCommand {
            name: TaskName::try_from(self.name)?,
            description: self
                .description
                .map(TaskDescription::try_from)
                .transpose()?,
        })
    }
}

#[utoipa::path(
    put,
    path = "/tasks/{id}",
    operation_id = "updateTask",
    tag = "tasks",
    params(("id" = String, Path, format = "uuid", description = "UUID da tarefa")),
    request_body = UpdateTaskRequest,
    responses(
        (status = 200, description = "Tarefa atualizada", body = TaskResponse),
        (status = 400, description = "Host, ID, nome ou JSON inválido", body = ErrorResponse),
        (status = 403, description = "Host não permitido", body = ErrorResponse),
        (status = 404, description = "Tarefa não encontrada", body = ErrorResponse),
        (status = 408, description = "Prazo de 10 segundos para receber o corpo excedido", body = ErrorResponse),
        (status = 413, description = "Corpo JSON acima de 64 KiB", body = ErrorResponse),
        (status = 415, description = "Content-Type incompatível", body = ErrorResponse),
        (status = 422, description = "JSON incompatível com o formato esperado", body = ErrorResponse),
        (status = 503, description = "API sobrecarregada ou banco temporariamente ocupado", body = ErrorResponse),
        (status = 500, description = "Erro de persistência", body = ErrorResponse)
    )
)]
pub async fn update_task(
    State(state): State<AppState>,
    ApiPath(id): ApiPath<TaskId>,
    ApiJson(command): ApiJson<UpdateTaskRequest>,
) -> Result<Json<TaskResponse>, ApiError> {
    let task = state
        .tasks
        .update
        .execute(id, command)
        .await?
        .ok_or_else(|| ApiError::NotFound("tarefa não encontrada".to_string()))?;

    Ok(Json(task.into()))
}
