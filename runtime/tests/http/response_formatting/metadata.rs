use std::sync::Arc;

use arcadia_framework::http::request_metadata::{
    ClientIpOptions, LanguageOptions, RequestIdOptions, RequestMetadataOptions,
};
use axum::http::{HeaderName, HeaderValue, Method, header};
use serde_json::Value;

use super::{application, json, request, send};

#[tokio::test]
async fn defaults_keep_bodies_raw_and_resolve_language_and_tcp_peer() {
    let router = application().into_router();
    let mut req = request(Method::GET, "/metadata");
    req.headers_mut().insert("accept-language", HeaderValue::from_static("ru;q=0.5, de;q=0.9"));
    req.headers_mut().insert("x-forwarded-for", HeaderValue::from_static("203.0.113.7"));
    req.headers_mut().insert("x-request-id", HeaderValue::from_static("client-4"));
    let response = send(&router, req).await;
    assert!(!response.headers().contains_key("x-request-id"));
    assert!(!response.headers().contains_key("x-client-ip"));
    assert!(!response.headers().contains_key(header::CONTENT_LANGUAGE));
    let body = json(response).await;
    assert_eq!(body["id"], Value::Null);
    assert_eq!(body["ip"], "192.0.2.4");
    assert_eq!(body["language"], "de");
}

#[tokio::test]
async fn enabled_metadata_propagates_valid_ids_and_ignores_forged_ips() {
    let options = RequestMetadataOptions {
        request_id: Some(RequestIdOptions {
            accept_incoming: true,
            generate: Arc::new(|_| "generated".into()),
            ..Default::default()
        }),
        client_ip: Some(ClientIpOptions {
            response_header: Some(HeaderName::from_static("x-client-ip")),
        }),
        language: Some(LanguageOptions {
            supported: vec!["en".into(), "ru".into()],
            response_header: Some(header::CONTENT_LANGUAGE),
            fallback: Some("en".into()),
            ..Default::default()
        }),
    };
    let router = application().request_metadata(options).into_router();
    let mut req = request(Method::GET, "/metadata");
    req.headers_mut().insert("x-request-id", HeaderValue::from_static("frontend.001"));
    req.headers_mut().insert("x-user-language", HeaderValue::from_static("ru-RU"));
    req.headers_mut().insert("accept-language", HeaderValue::from_static("en"));
    req.headers_mut().insert("x-forwarded-for", HeaderValue::from_static("203.0.113.7"));
    let response = send(&router, req).await;
    assert_eq!(response.headers()["x-request-id"], "frontend.001");
    assert_eq!(response.headers()["x-client-ip"], "192.0.2.4");
    assert_eq!(response.headers()[header::CONTENT_LANGUAGE], "ru");
    assert_eq!(response.headers()[header::CACHE_CONTROL], "private, no-store");
    assert_eq!(json(response).await["id"], "frontend.001");

    let mut req = request(Method::GET, "/metadata");
    req.headers_mut().insert("x-request-id", HeaderValue::from_static("invalid id"));
    req.headers_mut().insert("x-user-language", HeaderValue::from_static("ru;"));
    req.headers_mut().insert("accept-language", HeaderValue::from_static("ru;q=0, de;q=1"));
    let response = send(&router, req).await;
    assert_eq!(response.headers()["x-request-id"], "generated");
    assert_eq!(response.headers()[header::CONTENT_LANGUAGE], "en");
}

#[tokio::test]
async fn defaults_generate_distinct_uuid_requests_and_allow_disabling_other_metadata() {
    let options = RequestMetadataOptions {
        request_id: Some(RequestIdOptions::default()),
        client_ip: None,
        language: None,
    };
    let router = application().request_metadata(options).into_router();
    let mut ids = Vec::new();
    for _ in 0..2 {
        let mut req = request(Method::GET, "/metadata");
        req.headers_mut().insert("x-request-id", HeaderValue::from_static("ignored"));
        let response = send(&router, req).await;
        let id = response.headers()["x-request-id"].to_str().unwrap().to_owned();
        assert_eq!(uuid::Uuid::parse_str(&id).unwrap().get_version_num(), 4);
        let body = json(response).await;
        assert_eq!(body["ip"], Value::Null);
        assert_eq!(body["language"], Value::Null);
        ids.push(id);
    }
    assert_ne!(ids[0], ids[1]);
}
