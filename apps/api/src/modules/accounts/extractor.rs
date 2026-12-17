use axum::extract::FromRequestParts;
use axum::http::request::Parts;

use crate::shared::error::{ApiError, request_id_from_extensions};

use super::model::CurrentUser;

impl<S> FromRequestParts<S> for CurrentUser
where
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        parts
            .extensions
            .get::<CurrentUser>()
            .cloned()
            .ok_or_else(|| {
                ApiError::unauthorized()
                    .with_request_id(request_id_from_extensions(&parts.extensions))
            })
    }
}
