mod swagger_options;
mod swagger_presets;

#[path = "../support/logs.rs"]
mod logs;

use std::fs::{self, File};

use arcadia_framework::{ApplicationFactory, Module, ModuleContext};
use axum::{body::Body, http::Request};
use tower::ServiceExt;

struct RootModule;

impl Module for RootModule {
    fn register(self, _: &mut ModuleContext) {}

    fn openapi() -> utoipa::openapi::OpenApi {
        utoipa::openapi::OpenApi::default()
    }
}

#[tokio::test]
async fn swagger_is_opt_in() {
    logs::init_log();
    let response = ApplicationFactory::create(RootModule)
        .into_router()
        .oneshot(Request::builder().uri("/docs/").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(response.status(), 404);

    logs::init_log();
    let response = ApplicationFactory::create(RootModule)
        .swagger(RootModule::openapi())
        .into_router()
        .oneshot(Request::builder().uri("/docs/").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(response.status(), 200);
}

#[tokio::test]
async fn logs_swagger_requests() {
    logs::init_log();
    let router =
        ApplicationFactory::create(RootModule).swagger(RootModule::openapi()).into_router();

    let path = std::env::temp_dir().join(format!("arcadia-swagger-{}.log", std::process::id()));
    let file = File::create(&path).unwrap();
    let subscriber = tracing_subscriber::fmt()
        .with_ansi(false)
        .with_writer(move || file.try_clone().unwrap())
        .finish();
    let context = tracing::subscriber::set_default(subscriber);

    for path in ["/docs/", "/docs/openapi.json"] {
        let response = router
            .clone()
            .oneshot(Request::builder().uri(path).body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(response.status(), 200);
    }
    drop(context);
    let logs = fs::read_to_string(&path).unwrap();
    fs::remove_file(path).unwrap();
    assert!(logs.contains("GET /docs/ 200"));
    assert!(logs.contains("GET /docs/openapi.json 200"));
}
