use super::list_response::ListResponse;
use crate::app_state::AppState;
use crate::infra::http::error::{ApiError, ErrorResponse};
use crate::infra::http::json::{ApiJson, IntoCommand};
use axum::{Json, extract::State, http::StatusCode};
use serde::Deserialize;

use crate::features::list::domain::list_name::ListName;

#[derive(Deserialize, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateListRequest {
    #[schema(max_length = 100)]
    name: String,
}

impl IntoCommand for CreateListRequest {
    type Command = ListName;

    fn into_command(self) -> Result<ListName, ApiError> {
        Ok(ListName::try_from(self.name)?)
    }
}

#[utoipa::path(
    post,
    path = "/lists",
    operation_id = "createList",
    tag = "lists",
    request_body = CreateListRequest,
    responses(
        (status = 201, description = "Lista criada", body = ListResponse),
        (status = 400, description = "Host ou nome inválido, ou JSON malformado", body = ErrorResponse),
        (status = 403, description = "Host não permitido", body = ErrorResponse),
        (status = 408, description = "Prazo de 10 segundos para receber o corpo excedido", body = ErrorResponse),
        (status = 413, description = "Corpo JSON acima de 64 KiB", body = ErrorResponse),
        (status = 415, description = "Content-Type incompatível", body = ErrorResponse),
        (status = 422, description = "JSON incompatível com o formato esperado", body = ErrorResponse),
        (status = 503, description = "API sobrecarregada ou banco temporariamente ocupado", body = ErrorResponse),
        (status = 500, description = "Erro de persistência", body = ErrorResponse),
    )
)]
pub async fn create_list(
    State(state): State<AppState>,
    ApiJson(name): ApiJson<CreateListRequest>,
) -> Result<(StatusCode, Json<ListResponse>), ApiError> {
    let list = state.lists.create.execute(name).await?;

    Ok((StatusCode::CREATED, Json(list.into())))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{body::Body, extract::FromRequest, http::Request};

    #[tokio::test]
    async fn validates_list_name_during_extraction() {
        let request = Request::builder()
            .header("content-type", "application/json")
            .body(Body::from(r#"{"name":"   "}"#))
            .expect("a requisição de teste deveria ser construída");

        let result = ApiJson::<CreateListRequest>::from_request(request, &()).await;
        assert!(matches!(result, Err(ApiError::BadRequest(_))));
    }
}
