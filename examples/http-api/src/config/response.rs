use std::sync::Arc;

use arcadia_framework::http::response::{ResponseContext, ResponseFormatting};
use axum::http::HeaderName;
use serde::Serialize;
use serde_json::{Value, json};
use utoipa::ToSchema;

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
struct RequestDetails {
    request_id: Option<String>,
    client_ip: Option<String>,
    language: Option<String>,
    path: String,
    method: String,
    status: u16,
    duration: String,
}

impl From<&ResponseContext> for RequestDetails {
    fn from(context: &ResponseContext) -> Self {
        Self {
            request_id: context.request.request_id.clone(),
            client_ip: context.request.client_ip.map(|ip| ip.to_string()),
            language: context.request.language.clone(),
            path: context.request.path.clone(),
            method: context.request.method.to_string(),
            status: context.status.as_u16(),
            duration: context.duration(),
        }
    }
}

#[derive(Serialize, ToSchema)]
pub struct SuccessEnvelope {
    #[serde(flatten)]
    request: RequestDetails,
    data: Value,
}

#[derive(Serialize, ToSchema)]
pub struct ErrorEnvelope {
    #[serde(flatten)]
    request: RequestDetails,
    error: Value,
}

pub fn response_formatting() -> ResponseFormatting {
    ResponseFormatting {
        success: Some(Arc::new(|context, data| {
            json!(SuccessEnvelope { request: context.into(), data })
        })),
        error: Some(Arc::new(|context, error| {
            json!(ErrorEnvelope { request: context.into(), error })
        })),
        duration_header: Some(HeaderName::from_static("x-response-time")),
        ..ResponseFormatting::default()
    }
}
