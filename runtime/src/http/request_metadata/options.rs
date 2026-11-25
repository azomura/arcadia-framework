use std::sync::Arc;

use axum::{extract::Request, http::HeaderName};

pub type RequestIdGenerator = Arc<dyn Fn(&Request) -> String + Send + Sync>;

#[derive(Clone)]
pub struct RequestIdOptions {
    pub header: HeaderName,
    /// Reuse a valid incoming ID. Enable only when propagation is desired.
    pub accept_incoming: bool,
    pub generate: RequestIdGenerator,
}

impl Default for RequestIdOptions {
    fn default() -> Self {
        Self {
            header: HeaderName::from_static("x-request-id"),
            accept_incoming: false,
            generate: Arc::new(|_| uuid::Uuid::new_v4().to_string()),
        }
    }
}

#[derive(Clone, Default)]
pub struct ClientIpOptions {
    /// Optional response header containing the TCP peer IP.
    pub response_header: Option<HeaderName>,
}

#[derive(Clone)]
pub struct LanguageOptions {
    pub request_header: HeaderName,
    pub response_header: Option<HeaderName>,
    pub fallback: Option<String>,
    pub supported: Vec<String>,
}

impl Default for LanguageOptions {
    fn default() -> Self {
        Self {
            request_header: HeaderName::from_static("x-user-language"),
            response_header: None,
            fallback: None,
            supported: Vec::new(),
        }
    }
}

#[derive(Clone)]
pub struct RequestMetadataOptions {
    pub request_id: Option<RequestIdOptions>,
    pub client_ip: Option<ClientIpOptions>,
    pub language: Option<LanguageOptions>,
}

impl Default for RequestMetadataOptions {
    fn default() -> Self {
        Self {
            request_id: None,
            client_ip: Some(ClientIpOptions::default()),
            language: Some(LanguageOptions::default()),
        }
    }
}
