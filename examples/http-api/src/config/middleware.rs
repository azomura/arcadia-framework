use arcadia_framework::http::request_metadata::{
    ClientIpOptions, LanguageOptions, RequestIdOptions, RequestMetadataOptions,
};
use axum::http::{HeaderName, header};

pub fn request_metadata() -> RequestMetadataOptions {
    RequestMetadataOptions {
        request_id: Some(RequestIdOptions { accept_incoming: true, ..RequestIdOptions::default() }),
        client_ip: Some(ClientIpOptions {
            response_header: Some(HeaderName::from_static("x-client-ip")),
        }),
        language: Some(LanguageOptions {
            response_header: Some(header::CONTENT_LANGUAGE),
            supported: ["en", "ru", "de"].map(String::from).to_vec(),
            fallback: Some("en".into()),
            ..LanguageOptions::default()
        }),
    }
}
