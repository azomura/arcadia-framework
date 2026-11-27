use arcadia_framework::ModuleContext;
use axum::{
    Json, Router,
    body::{Body, to_bytes},
    http::{Method, StatusCode, header},
    response::Response,
    routing::get,
};
use serde_json::json;

use super::{application, request, send};
use arcadia_framework::http::response::{PreserveResponse, ResponseFormatting};

pub(super) fn register(context: &mut ModuleContext) {
    context.merge(
        Router::new()
            .route(
                "/preserve",
                get(|| async {
                    let mut response = Response::new(Body::from(r#"{"ok":true}"#));
                    response
                        .headers_mut()
                        .insert(header::CONTENT_TYPE, "application/json".parse().unwrap());
                    response.extensions_mut().insert(PreserveResponse);
                    response
                }),
            )
            .route(
                "/encoded",
                get(|| async { ([(header::CONTENT_ENCODING, "gzip")], Json(json!({"ok":true}))) }),
            )
            .route(
                "/stream",
                get(|| async {
                    (
                        [(header::CONTENT_TYPE, "application/json")],
                        Body::from_stream(Body::from(r#"{"ok":true}"#).into_data_stream()),
                    )
                }),
            )
            .route("/large", get(|| async { Json(json!({"data":"12345678901234567890"})) }))
            .route("/text", get(|| async { "hello" }))
            .route(
                "/problem-json",
                get(|| async {
                    (
                        StatusCode::BAD_REQUEST,
                        [(header::CONTENT_TYPE, "Application/Problem+JSON; charset=utf-8")],
                        r#"{"message":"Bad request"}"#,
                    )
                }),
            )
            .route(
                "/partial",
                get(|| async { (StatusCode::PARTIAL_CONTENT, Json(json!({"ok":true}))) }),
            ),
    );
}

#[tokio::test]
async fn wraps_mixed_case_json_media_types_with_parameters() {
    let router = application().response_formatting(ResponseFormatting::envelopes()).into_router();
    let response = send(&router, request(Method::GET, "/problem-json")).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    assert_eq!(response.headers()[header::CONTENT_TYPE], "application/json");
    assert_eq!(super::json(response).await["error"]["message"], "Bad request");
}

#[tokio::test]
async fn body_conversion_preserves_streams_encodings_size_limits_and_explicit_opt_out() {
    let options = ResponseFormatting { max_body_bytes: 20, ..ResponseFormatting::envelopes() };
    let router = application().response_formatting(options).into_router();
    for path in ["/preserve", "/encoded", "/stream", "/partial"] {
        let response = send(&router, request(Method::GET, path)).await;
        assert_eq!(
            to_bytes(response.into_body(), 1024).await.unwrap(),
            br#"{"ok":true}"#.as_slice()
        );
    }
    let response = send(&router, request(Method::GET, "/large")).await;
    assert_eq!(super::json(response).await["data"], "12345678901234567890");
    let response = send(&router, request(Method::GET, "/text")).await;
    assert_eq!(to_bytes(response.into_body(), 1024).await.unwrap(), "hello");
}
