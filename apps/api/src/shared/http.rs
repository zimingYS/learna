use axum::Json;
use axum::extract::{FromRequest, Request};
use serde::de::DeserializeOwned;

use crate::shared::error::{ApiError, request_id_from_extensions};

/// JSON request extractor that maps malformed bodies to the API error envelope.
#[derive(Debug, Clone)]
pub struct ApiJson<T>(pub T);

impl<S, T> FromRequest<S> for ApiJson<T>
where
    S: Send + Sync,
    T: DeserializeOwned,
{
    type Rejection = ApiError;

    async fn from_request(request: Request, state: &S) -> Result<Self, Self::Rejection> {
        let request_id = request_id_from_extensions(request.extensions());

        match Json::<T>::from_request(request, state).await {
            Ok(Json(value)) => Ok(Self(value)),
            Err(_) => {
                Err(ApiError::validation_message("请求体必须是合法的 JSON")
                    .with_request_id(request_id))
            }
        }
    }
}
