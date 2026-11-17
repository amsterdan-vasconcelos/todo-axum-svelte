use crate::app_state::AppState;
use crate::infra::http::error::{ApiError, ErrorResponse};
use crate::infra::http::json::{ApiJson, IntoCommand};
use crate::infra::http::path::ApiPath;
use axum::{Json, extract::State};
use serde::Deserialize;

use super::list_response::ListResponse;
use crate::features::list::domain::{list_id::ListId, list_name::ListName};

#[derive(Deserialize, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
pub struct UpdateListRequest {
    #[schema(max_length = 100)]
    name: String,
}

impl IntoCommand for UpdateListRequest {
    type Command = ListName;

    fn into_command(self) -> Result<ListName, ApiError> {
        Ok(ListName::try_from(self.name)?)
    }
}

#[utoipa::path(
    put,
    path = "/lists/{id}",
    operation_id = "updateList",
    tag = "lists",
    params(("id" = String, Path, format = "uuid", description = "UUID da lista")),
    request_body = UpdateListRequest,
    responses(
        (status = 200, description = "Lista atualizada", body = ListResponse),
        (status = 400, description = "Host, ID, nome ou JSON inválido", body = ErrorResponse),
        (status = 403, description = "Host não permitido", body = ErrorResponse),
        (status = 404, description = "Lista não encontrada", body = ErrorResponse),
        (status = 408, description = "Prazo de 10 segundos para receber o corpo excedido", body = ErrorResponse),
        (status = 413, description = "Corpo JSON acima de 64 KiB", body = ErrorResponse),
        (status = 415, description = "Content-Type incompatível", body = ErrorResponse),
        (status = 422, description = "JSON incompatível com o formato esperado", body = ErrorResponse),
        (status = 503, description = "API sobrecarregada ou banco temporariamente ocupado", body = ErrorResponse),
        (status = 500, description = "Erro de persistência", body = ErrorResponse),
    )
)]
pub async fn update_list(
    State(state): State<AppState>,
    ApiPath(id): ApiPath<ListId>,
    ApiJson(name): ApiJson<UpdateListRequest>,
) -> Result<Json<ListResponse>, ApiError> {
    let list = state
        .lists
        .update
        .execute(id, name)
        .await?
        .ok_or_else(|| ApiError::NotFound("lista não encontrada".to_string()))?;

    Ok(Json(list.into()))
}
