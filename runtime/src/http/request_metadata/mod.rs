mod language;
mod options;

pub use options::{
    ClientIpOptions, LanguageOptions, RequestIdGenerator, RequestIdOptions, RequestMetadataOptions,
};

use std::net::{IpAddr, SocketAddr};

use axum::{
    extract::{ConnectInfo, Request},
    http::{HeaderMap, HeaderValue},
};

#[derive(Clone, Debug)]
pub struct RequestMetadata {
    pub request_id: Option<String>,
    pub client_ip: Option<IpAddr>,
    pub language: Option<String>,
    pub method: axum::http::Method,
    pub path: String,
}

impl RequestMetadata {
    pub(crate) fn read(options: &RequestMetadataOptions, request: &Request) -> Self {
        let headers = request.headers();
        let request_id = options.request_id.as_ref().map(|options| {
            let incoming = options
                .accept_incoming
                .then(|| headers.get(&options.header)?.to_str().ok())
                .flatten()
                .filter(|id| valid_id(id));
            incoming.map(str::to_owned).unwrap_or_else(|| {
                let id = (options.generate)(request);
                if valid_id(&id) { id } else { uuid::Uuid::new_v4().to_string() }
            })
        });
        let client_ip = options.client_ip.as_ref().and_then(|_| {
            request.extensions().get::<ConnectInfo<SocketAddr>>().map(|peer| peer.0.ip())
        });
        let language =
            options.language.as_ref().and_then(|options| language::read(options, headers));

        Self {
            request_id,
            client_ip,
            language,
            method: request.method().clone(),
            path: request.uri().path().to_owned(),
        }
    }

    pub(crate) fn write_headers(&self, options: &RequestMetadataOptions, headers: &mut HeaderMap) {
        if let Some((options, id)) = options.request_id.as_ref().zip(self.request_id.as_deref())
            && let Ok(value) = HeaderValue::from_str(id)
        {
            super::write_metadata_header(headers, &options.header, value);
        }
        if let Some((name, ip)) = options
            .client_ip
            .as_ref()
            .and_then(|options| options.response_header.as_ref())
            .zip(self.client_ip)
            && let Ok(value) = HeaderValue::from_str(&ip.to_string())
        {
            super::write_metadata_header(headers, name, value);
        }
        if let Some(options) = &options.language {
            language::write_headers(options, self.language.as_deref(), headers);
        }
    }
}

fn valid_id(id: &str) -> bool {
    (1..=128).contains(&id.len())
        && id.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
}
