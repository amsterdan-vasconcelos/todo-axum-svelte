use crate::app_state::AppState;
use crate::infra::http::error::{ApiError, ErrorResponse};
use axum::{Json, extract::State};

use super::list_response::ListResponse;
use crate::infra::http::pagination::{ApiPagination, PageResponse, PaginationQuery};

#[utoipa::path(
    get,
    path = "/lists",
    operation_id = "listLists",
    tag = "lists",
    params(PaginationQuery),
    responses(
        (status = 200, description = "Página de listas", body = PageResponse<ListResponse>),
        (status = 400, description = "Host ou paginação inválida", body = ErrorResponse),
        (status = 403, description = "Host não permitido", body = ErrorResponse),
        (status = 503, description = "API sobrecarregada ou banco temporariamente ocupado", body = ErrorResponse),
        (status = 500, description = "Erro de persistência", body = ErrorResponse),
    )
)]
pub async fn list_lists(
    State(state): State<AppState>,
    ApiPagination(pagination): ApiPagination,
) -> Result<Json<PageResponse<ListResponse>>, ApiError> {
    let page = state.lists.list.execute(pagination).await?;

    Ok(Json(PageResponse::from_page(page)))
}
