use std::sync::Arc;

use arcadia_framework::http::{
    request_metadata::{RequestIdOptions, RequestMetadataOptions},
    response::ResponseFormatting,
};
use axum::{
    body::to_bytes,
    http::{Method, StatusCode, header},
};
use serde_json::json as value;

use super::{application, json, request, send};

#[tokio::test]
async fn envelopes_wrap_success_errors_and_fallbacks_without_changing_status() {
    let metadata = RequestMetadataOptions {
        request_id: Some(RequestIdOptions {
            generate: Arc::new(|_| "test-id".into()),
            ..Default::default()
        }),
        ..Default::default()
    };
    let router = application()
        .request_metadata(metadata)
        .response_formatting(ResponseFormatting::envelopes())
        .into_router();
    let response = send(&router, request(Method::POST, "/created?secret=removed")).await;
    assert_eq!(response.status(), 201);
    assert_eq!(response.headers()[header::LOCATION], "/messages/1");
    assert_eq!(response.headers()["x-request-id"], "test-id");
    let timing = response.headers()["x-response-time"].to_str().unwrap().to_owned();
    let created_body = to_bytes(response.into_body(), 1024).await.unwrap();
    let created_text = std::str::from_utf8(&created_body).unwrap();
    assert!(created_text.starts_with(r#"{"meta":"#));
    let created: serde_json::Value = serde_json::from_str(created_text).unwrap();
    assert_eq!(created["data"], value!({"id": 1}));
    assert_eq!(created["meta"]["requestId"], "test-id");
    assert_eq!(created["meta"]["duration"], timing);
    assert_eq!(created["meta"]["path"], "/created");

    let response = send(&router, request(Method::GET, "/error")).await;
    assert_eq!(response.status(), StatusCode::BAD_GATEWAY);
    let error = json(response).await;
    assert_eq!(error["meta"]["requestId"], "test-id");
    assert_eq!(error["error"]["message"], "Service unavailable");
    assert!(!error.to_string().contains("private upstream"));

    let response = send(&router, request(Method::GET, "/missing")).await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    assert_eq!(json(response).await["error"]["error"], "not_found");

    let response = send(&router, request(Method::POST, "/")).await;
    assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED);
    assert_eq!(json(response).await["error"]["message"], "Method Not Allowed");
}

#[tokio::test]
async fn success_and_error_formatters_and_request_selection_are_independent() {
    let options = ResponseFormatting {
        success: Some(Arc::new(
            |context, payload| value!({"result": payload, "code": context.status.as_u16()}),
        )),
        should_format: Arc::new(|context| context.request.path == "/"),
        ..Default::default()
    };
    let router = application().response_formatting(options).into_router();
    let response = send(&router, request(Method::GET, "/")).await;
    assert_eq!(json(response).await, value!({"result": {"message": "Hello"}, "code": 200}));
    let response = send(&router, request(Method::POST, "/created")).await;
    assert_eq!(json(response).await, value!({"id": 1}));
    let response = send(&router, request(Method::GET, "/error")).await;
    assert_eq!(
        json(response).await,
        value!({"error": "upstream", "message": "Service unavailable"})
    );
}
