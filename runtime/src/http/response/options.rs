use std::{sync::Arc, time::Duration};

use axum::http::{HeaderName, StatusCode};
use serde_json::{Value, json};

use super::super::request_metadata::RequestMetadata;
use super::{ResponseSchemas, format_duration};

pub type ResponseFormatter = Arc<dyn Fn(&ResponseContext, Value) -> Value + Send + Sync>;
pub type ResponseSelector = Arc<dyn Fn(&ResponseContext) -> bool + Send + Sync>;

pub struct ResponseContext {
    pub request: RequestMetadata,
    pub status: StatusCode,
    pub elapsed: Duration,
}

impl ResponseContext {
    pub fn duration(&self) -> String {
        format_duration(self.elapsed)
    }

    pub fn metadata(&self) -> Value {
        let mut metadata = json!({
            "status": self.status.as_u16(),
            "duration": self.duration(),
            "method": self.request.method.as_str(),
            "path": self.request.path,
        });
        if let Some(id) = &self.request.request_id {
            metadata["requestId"] = json!(id);
        }
        if let Some(ip) = self.request.client_ip {
            metadata["clientIp"] = json!(ip);
        }
        if let Some(language) = &self.request.language {
            metadata["language"] = json!(language);
        }
        metadata
    }
}

pub struct ResponseFormatting {
    pub success: Option<ResponseFormatter>,
    pub error: Option<ResponseFormatter>,
    pub duration_header: Option<HeaderName>,
    pub schemas: ResponseSchemas,
    pub max_body_bytes: usize,
    pub should_format: ResponseSelector,
}

impl Default for ResponseFormatting {
    fn default() -> Self {
        Self {
            success: None,
            error: None,
            duration_header: None,
            schemas: ResponseSchemas::default(),
            max_body_bytes: 1024 * 1024,
            should_format: Arc::new(|_| true),
        }
    }
}

impl ResponseFormatting {
    pub fn envelopes() -> Self {
        Self {
            success: Some(Arc::new(
                |context, data| json!({"meta": context.metadata(), "data": data}),
            )),
            error: Some(Arc::new(
                |context, error| json!({"meta": context.metadata(), "error": error}),
            )),
            duration_header: Some(HeaderName::from_static("x-response-time")),
            schemas: ResponseSchemas::envelopes(),
            ..Self::default()
        }
    }

    pub(super) fn formatter(&self, status: StatusCode) -> Option<&ResponseFormatter> {
        if status.is_success() {
            self.success.as_ref()
        } else if status.is_client_error() || status.is_server_error() {
            self.error.as_ref()
        } else {
            None
        }
    }
}
