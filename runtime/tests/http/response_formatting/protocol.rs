use std::sync::Arc;

use arcadia_framework::{
    Module,
    http::{
        request_metadata::{ClientIpOptions, RequestIdOptions, RequestMetadataOptions},
        response::ResponseFormatting,
    },
};
use axum::{
    body::to_bytes,
    http::{Method, header},
};

use super::{Fixture, application, json, request, send};

#[tokio::test]
async fn metadata_headers_cover_no_content_and_head_but_swagger_stays_openapi() {
    let metadata = RequestMetadataOptions {
        request_id: Some(RequestIdOptions::default()),
        ..Default::default()
    };
    let router = application()
        .swagger(Fixture::openapi())
        .request_metadata(metadata)
        .response_formatting(ResponseFormatting::envelopes())
        .into_router();
    for (method, path, status) in [(Method::DELETE, "/empty", 204), (Method::HEAD, "/", 200)] {
        let response = send(&router, request(method, path)).await;
        assert_eq!(response.status(), status);
        assert!(response.headers().contains_key("x-response-time"));
        assert!(response.headers().contains_key("x-request-id"));
        assert!(to_bytes(response.into_body(), 1024).await.unwrap().is_empty());
    }

    let document = send(&router, request(Method::GET, "/docs/openapi.json")).await;
    assert!(!document.headers().contains_key("x-response-time"));
    assert!(json(document).await.get("openapi").is_some());
}

#[tokio::test]
async fn invalid_generator_and_reserved_response_headers_cannot_corrupt_the_response() {
    let options = RequestMetadataOptions {
        request_id: Some(RequestIdOptions {
            generate: Arc::new(|_| "bad\r\nid".into()),
            ..Default::default()
        }),
        client_ip: Some(ClientIpOptions { response_header: Some(header::CONTENT_LENGTH) }),
        ..Default::default()
    };
    let router = application().request_metadata(options).into_router();
    let response = send(&router, request(Method::GET, "/metadata")).await;
    let id = response.headers()["x-request-id"].to_str().unwrap().to_owned();
    assert_eq!(uuid::Uuid::parse_str(&id).unwrap().get_version_num(), 4);
    assert_ne!(
        response.headers().get(header::CONTENT_LENGTH).and_then(|value| value.to_str().ok()),
        Some("192.0.2.4")
    );
    assert_eq!(json(response).await["id"], id);
}
