use axum::{
    Json,
    extract::{FromRequest, Request},
};
use serde::de::DeserializeOwned;

use super::error::ApiError;

pub struct ApiJson<T: IntoCommand>(pub T::Command);

pub trait IntoCommand {
    type Command;

    fn into_command(self) -> Result<Self::Command, ApiError>;
}

impl<S, T> FromRequest<S> for ApiJson<T>
where
    S: Send + Sync,
    T: DeserializeOwned + IntoCommand,
{
    type Rejection = ApiError;

    async fn from_request(request: Request, state: &S) -> Result<Self, Self::Rejection> {
        let Json(value) = Json::<T>::from_request(request, state).await?;
        Ok(Self(value.into_command()?))
    }
}
