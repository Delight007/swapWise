use axum::extract::Request;
use axum::middleware::Next;
use axum::response::Response;
use tracing::Instrument;
use uuid::Uuid;

/// Correlation ID for a single HTTP request.
#[derive(Debug, Clone, Copy)]
pub struct RequestId(pub Uuid);

impl RequestId {
    pub fn as_header_value(&self) -> axum::http::HeaderValue {
        axum::http::HeaderValue::from_str(&self.0.to_string())
            .unwrap_or_else(|_| axum::http::HeaderValue::from_static("invalid"))
    }
}

/// Generates a request ID, stores it in request extensions for downstream
/// middleware/handlers, adds it to the `x-request-id` response header, and
/// records it on the tracing span so all request logs correlate.
pub async fn request_id(mut req: Request, next: Next) -> Response {
    let id = RequestId(Uuid::new_v4());
    req.extensions_mut().insert(id);

    let span = tracing::info_span!("http_request", request_id = %id.0);
    let mut response = next.run(req).instrument(span).await;

    response
        .headers_mut()
        .insert("x-request-id", id.as_header_value());
    response
}
