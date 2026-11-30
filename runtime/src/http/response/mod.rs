mod body;
mod options;
mod schema;
mod timing;

use std::{sync::Arc, time::Instant};

use axum::{
    extract::{Request, State},
    http::{HeaderValue, Method, StatusCode},
    middleware::Next,
    response::Response,
};

use super::request_metadata::{RequestMetadata, RequestMetadataOptions};

pub use options::{ResponseContext, ResponseFormatter, ResponseFormatting, ResponseSelector};
pub use schema::{ResponseEnvelopeSchema, ResponseSchemas};
pub use timing::format_duration;

/// Attach to a response to preserve its body when application-wide formatting is enabled.
#[derive(Clone, Copy, Debug)]
pub struct PreserveResponse;

#[derive(Default)]
pub(crate) struct ResponseLayer {
    pub metadata: RequestMetadataOptions,
    pub formatting: ResponseFormatting,
}

pub(crate) async fn execute(
    State(layer): State<Arc<ResponseLayer>>, mut request: Request, next: Next,
) -> Response {
    let started = Instant::now();
    let metadata = RequestMetadata::read(&layer.metadata, &request);
    request.extensions_mut().insert(metadata.clone());
    request.extensions_mut().insert(Arc::clone(&layer));
    let mut response = next.run(request).await;
    let context = ResponseContext {
        request: metadata,
        status: response.status(),
        elapsed: started.elapsed(),
    };

    if response.extensions().get::<PreserveResponse>().is_none()
        && let Some(formatter) = layer.formatting.formatter(context.status)
        && (layer.formatting.should_format)(&context)
    {
        if let Some(name) = &layer.formatting.duration_header
            && let Ok(value) = HeaderValue::from_str(&context.duration())
        {
            super::write_metadata_header(response.headers_mut(), name, value);
        }
        if context.request.method != Method::HEAD
            && !matches!(context.status, StatusCode::NO_CONTENT | StatusCode::RESET_CONTENT)
        {
            response =
                body::format(response, &context, formatter, layer.formatting.max_body_bytes).await;
        }
    }

    context.request.write_headers(&layer.metadata, response.headers_mut());
    response
}
