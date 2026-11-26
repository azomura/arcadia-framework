#[path = "../support/logs.rs"]
mod logs;

use std::fs::{self, File};

use arcadia_framework::{
    ApplicationFactory, HttpException, Module, ModuleContext, http::HttpPipeline,
};
use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode},
    routing::get,
};
use tower::ServiceExt;

struct TestModule;

impl Module for TestModule {
    fn register(self, context: &mut ModuleContext) {
        context.merge(Router::new().route(
            "/",
            get(|| async {
                HttpException::new(StatusCode::BAD_GATEWAY, "bad_gateway", "Could not connect")
                    .with_diagnostic("connection refused at 127.0.0.1:50051")
            }),
        ));
    }

    fn openapi() -> utoipa::openapi::OpenApi {
        utoipa::openapi::OpenApi::default()
    }
}

#[tokio::test]
async fn request_logs_include_diagnostics_without_exposing_them_in_json() {
    logs::init_log();
    let router = ApplicationFactory::create(TestModule).pipeline(HttpPipeline::new()).into_router();
    let path = std::env::temp_dir().join(format!("arcadia-diagnostics-{}.log", std::process::id()));
    let file = File::create(&path).unwrap();
    let subscriber = tracing_subscriber::fmt()
        .with_ansi(false)
        .with_max_level(tracing::Level::DEBUG)
        .with_writer(move || file.try_clone().unwrap())
        .finish();
    let context = tracing::subscriber::set_default(subscriber);
    let response = router.oneshot(Request::new(Body::empty())).await.unwrap();
    assert_eq!(response.status(), StatusCode::BAD_GATEWAY);
    let body = to_bytes(response.into_body(), 1024).await.unwrap();
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&body).unwrap(),
        serde_json::json!({"error": "bad_gateway", "message": "Could not connect"}),
    );
    drop(context);
    let contents = fs::read_to_string(&path).unwrap();
    fs::remove_file(path).unwrap();
    assert!(contents.contains("GET / 502"));
    let summary = contents.lines().find(|line| line.contains("ERROR")).unwrap();
    assert!(summary.contains("Could not connect"));
    assert!(!summary.contains("connection refused"));
    let diagnostic = contents
        .lines()
        .find(|line| line.contains("connection refused at 127.0.0.1:50051"))
        .unwrap();
    assert!(diagnostic.contains("DEBUG"));
}
