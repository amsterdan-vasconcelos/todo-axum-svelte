use axum::{Json, extract::State};

use super::task_response::TaskResponse;
use crate::infra::http::pagination::{ApiPagination, PageResponse, PaginationQuery};
use crate::{
    app_state::AppState,
    features::list::domain::list_id::ListId,
    infra::http::{
        error::{ApiError, ErrorResponse},
        path::ApiPath,
    },
};

#[utoipa::path(
    get,
    path = "/lists/{id}/tasks",
    operation_id = "listTasks",
    tag = "tasks",
    params(("id" = String, Path, format = "uuid", description = "UUID da lista"), PaginationQuery),
    responses(
        (status = 200, description = "Página de tarefas da lista", body = PageResponse<TaskResponse>),
        (status = 400, description = "Host, ID ou paginação inválida", body = ErrorResponse),
        (status = 403, description = "Host não permitido", body = ErrorResponse),
        (status = 404, description = "Lista não encontrada", body = ErrorResponse),
        (status = 503, description = "API sobrecarregada ou banco temporariamente ocupado", body = ErrorResponse),
        (status = 500, description = "Erro de persistência", body = ErrorResponse)
    )
)]
pub async fn list_tasks(
    State(state): State<AppState>,
    ApiPath(list_id): ApiPath<ListId>,
    ApiPagination(pagination): ApiPagination,
) -> Result<Json<PageResponse<TaskResponse>>, ApiError> {
    let page = state.tasks.list.execute(list_id, pagination).await?;

    Ok(Json(PageResponse::from_page(page)))
}
