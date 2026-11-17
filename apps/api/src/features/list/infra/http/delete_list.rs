use crate::app_state::AppState;
use crate::infra::http::error::{ApiError, ErrorResponse};
use crate::infra::http::path::ApiPath;
use axum::{extract::State, http::StatusCode};

use crate::features::list::domain::list_id::ListId;

#[utoipa::path(
    delete,
    path = "/lists/{id}",
    operation_id = "deleteList",
    tag = "lists",
    params(("id" = String, Path, format = "uuid", description = "UUID da lista")),
    responses(
        (status = 204, description = "Lista excluída"),
        (status = 400, description = "Host ou ID inválido", body = ErrorResponse),
        (status = 403, description = "Host não permitido", body = ErrorResponse),
        (status = 404, description = "Lista não encontrada", body = ErrorResponse),
        (status = 503, description = "API sobrecarregada ou banco temporariamente ocupado", body = ErrorResponse),
        (status = 500, description = "Erro de persistência", body = ErrorResponse),
    )
)]
pub async fn delete_list(
    State(state): State<AppState>,
    ApiPath(id): ApiPath<ListId>,
) -> Result<StatusCode, ApiError> {
    let deleted = state.lists.delete.execute(id).await?;

    if !deleted {
        return Err(ApiError::NotFound("lista não encontrada".to_string()));
    }

    Ok(StatusCode::NO_CONTENT)
}
