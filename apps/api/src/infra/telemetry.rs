use axum::extract::Request;
use axum::http::{HeaderName, HeaderValue};
use axum::middleware::Next;
use axum::response::Response;
use tracing_subscriber::EnvFilter;

use crate::shared::id::new_id;

/// Correlation header attached to every response.
pub const REQUEST_ID_HEADER: HeaderName = HeaderName::from_static("x-request-id");

/// Request ID stored in request extensions for error responses and handlers.
#[derive(Clone, Debug)]
pub struct RequestId(String);

impl RequestId {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Initialize tracing once for the process.
pub fn init() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    let _ = tracing_subscriber::fmt().with_env_filter(filter).try_init();
}

/// Assign a server-generated request ID and mirror it on the response.
pub async fn attach_request_id(mut request: Request, next: Next) -> Response {
    let request_id = new_id().to_string();
    request
        .extensions_mut()
        .insert(RequestId(request_id.clone()));

    let mut response = next.run(request).await;
    let header_value =
        HeaderValue::from_str(&request_id).expect("a UUID is always a valid header value");
    response
        .headers_mut()
        .insert(REQUEST_ID_HEADER, header_value);
    response
}
