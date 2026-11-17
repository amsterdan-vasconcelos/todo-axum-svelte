use axum::{Json, extract::State, http::StatusCode};
use serde::Deserialize;

use super::task_response::TaskResponse;
use crate::{
    app_state::AppState,
    features::{
        list::domain::list_id::ListId,
        task::{
            app::usecases::create_task::CreateTaskCommand,
            domain::{task_description::TaskDescription, task_name::TaskName},
        },
    },
    infra::http::{
        error::{ApiError, ErrorResponse},
        json::{ApiJson, IntoCommand},
    },
};

#[derive(Deserialize, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateTaskRequest {
    #[schema(format = "uuid")]
    list_id: String,
    #[schema(max_length = 200)]
    name: String,
    #[schema(max_length = 5000)]
    description: Option<String>,
}

impl IntoCommand for CreateTaskRequest {
    type Command = CreateTaskCommand;

    fn into_command(self) -> Result<Self::Command, ApiError> {
        let Ok(list_id) = self.list_id.parse::<ListId>() else {
            return Err(ApiError::BadRequest("ID da lista inválido".to_string()));
        };

        Ok(CreateTaskCommand {
            list_id,
            name: TaskName::try_from(self.name)?,
            description: self
                .description
                .map(TaskDescription::try_from)
                .transpose()?,
        })
    }
}

#[utoipa::path(
    post,
    path = "/tasks",
    operation_id = "createTask",
    tag = "tasks",
    request_body = CreateTaskRequest,
    responses(
        (status = 201, description = "Tarefa criada", body = TaskResponse),
        (status = 400, description = "Host, dados ou JSON inválidos", body = ErrorResponse),
        (status = 403, description = "Host não permitido", body = ErrorResponse),
        (status = 404, description = "Lista não encontrada", body = ErrorResponse),
        (status = 408, description = "Prazo de 10 segundos para receber o corpo excedido", body = ErrorResponse),
        (status = 413, description = "Corpo JSON acima de 64 KiB", body = ErrorResponse),
        (status = 415, description = "Content-Type incompatível", body = ErrorResponse),
        (status = 422, description = "JSON incompatível com o formato esperado", body = ErrorResponse),
        (status = 503, description = "API sobrecarregada ou banco temporariamente ocupado", body = ErrorResponse),
        (status = 500, description = "Erro de persistência", body = ErrorResponse)
    )
)]
pub async fn create_task(
    State(state): State<AppState>,
    ApiJson(command): ApiJson<CreateTaskRequest>,
) -> Result<(StatusCode, Json<TaskResponse>), ApiError> {
    let task = state.tasks.create.execute(command).await?;
    Ok((StatusCode::CREATED, Json(task.into())))
}
