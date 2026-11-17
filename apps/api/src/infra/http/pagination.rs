use axum::extract::{FromRequestParts, Query};
use axum::http::request::Parts;
use serde::{Deserialize, Serialize};

use super::error::ApiError;
use crate::shared::pagination::{Page, Pagination};

#[derive(Deserialize, utoipa::IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub(crate) struct PaginationQuery {
    #[serde(default = "default_limit")]
    #[param(minimum = 1, maximum = 100, default = 50)]
    limit: u32,
    #[serde(default)]
    #[param(minimum = 0, maximum = 4294967295u64, default = 0)]
    offset: u32,
}

fn default_limit() -> u32 {
    Pagination::DEFAULT_LIMIT
}

pub(crate) struct ApiPagination(pub(crate) Pagination);

impl<S: Send + Sync> FromRequestParts<S> for ApiPagination {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let Query(query) = Query::<PaginationQuery>::from_request_parts(parts, state)
            .await
            .map_err(|error| ApiError::BadRequest(error.body_text()))?;
        let pagination = Pagination::new(query.limit, query.offset)
            .map_err(|error| ApiError::BadRequest(error.to_string()))?;
        Ok(Self(pagination))
    }
}

#[derive(Serialize, utoipa::ToSchema)]
pub(crate) struct PageResponse<T> {
    items: Vec<T>,
    pagination: PaginationResponse,
}

#[derive(Serialize, utoipa::ToSchema)]
struct PaginationResponse {
    #[schema(minimum = 1, maximum = 100)]
    limit: u32,
    #[schema(minimum = 0, maximum = 4294967295u64)]
    offset: u32,
    has_more: bool,
}

impl<T> PageResponse<T> {
    pub(crate) fn from_page<U>(page: Page<U>) -> Self
    where
        T: From<U>,
    {
        Self {
            items: page.items.into_iter().map(T::from).collect(),
            pagination: PaginationResponse {
                limit: page.pagination.limit(),
                offset: page.pagination.offset(),
                has_more: page.has_more,
            },
        }
    }
}
