#[path = "response_formatting/body.rs"]
mod body;
#[path = "response_formatting/envelopes.rs"]
mod envelopes;
#[path = "../support/logs.rs"]
mod logs;
#[path = "response_formatting/metadata.rs"]
mod metadata;
#[path = "response_formatting/middleware.rs"]
mod middleware;
#[path = "response_formatting/protocol.rs"]
mod protocol;

use std::{net::SocketAddr, time::Duration};

use arcadia_framework::http::{request_metadata::RequestMetadata, response::format_duration};
use arcadia_framework::{Application, ApplicationFactory, HttpException, Module, ModuleContext};
use axum::{
    Extension, Json, Router,
    body::Body,
    extract::ConnectInfo,
    http::{Method, Request, StatusCode, header},
    routing::{delete, get, post},
};
use serde_json::{Value, json};
use tower::ServiceExt;

struct Fixture;

impl Module for Fixture {
    fn register(self, context: &mut ModuleContext) {
        context.merge(
            Router::new()
                .route("/", get(|| async { Json(json!({"message": "Hello"})) }))
                .route("/created", post(|| async {
                    (StatusCode::CREATED, [(header::LOCATION, "/messages/1")], Json(json!({"id": 1})))
                }))
                .route("/empty", delete(|| async { StatusCode::NO_CONTENT }))
                .route("/error", get(|| async {
                    HttpException::new(StatusCode::BAD_GATEWAY, "upstream", "Service unavailable")
                        .with_diagnostic("private upstream address")
                }))
                .route("/metadata", get(|Extension(meta): Extension<RequestMetadata>| async move {
                    Json(json!({"id": meta.request_id, "ip": meta.client_ip, "language": meta.language}))
                })),
        );
        body::register(context);
    }

    fn openapi() -> utoipa::openapi::OpenApi {
        utoipa::openapi::OpenApi::default()
    }
}

fn application() -> Application {
    logs::init_log();
    ApplicationFactory::create(Fixture)
}

async fn send(router: &Router, request: Request<Body>) -> axum::response::Response {
    router.clone().oneshot(request).await.unwrap()
}

fn request(method: Method, path: &str) -> Request<Body> {
    let mut request = Request::builder().method(method).uri(path).body(Body::empty()).unwrap();
    request.extensions_mut().insert(ConnectInfo(SocketAddr::from(([192, 0, 2, 4], 1234))));
    request
}

async fn json(response: axum::response::Response) -> Value {
    let bytes = axum::body::to_bytes(response.into_body(), 65_536).await.unwrap();
    serde_json::from_slice(&bytes).unwrap()
}

#[test]
fn duration_has_two_decimal_places_and_adaptive_units() {
    assert_eq!(format_duration(Duration::ZERO), "0.00 ms");
    assert_eq!(format_duration(Duration::from_micros(12_345)), "12.35 ms");
    assert_eq!(format_duration(Duration::from_millis(1_234)), "1.23 s");
    assert_eq!(format_duration(Duration::from_millis(75_000)), "1.25 min");
}
