use std::sync::Mutex;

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
    let response = ApplicationFactory::create(RootModule)
        .into_router()
        .oneshot(Request::builder().uri("/docs/").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(response.status(), 404);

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
    let router =
        ApplicationFactory::create(RootModule).swagger(RootModule::openapi()).into_router();

    static LOGS: Mutex<Vec<u8>> = Mutex::new(Vec::new());
    let subscriber = tracing_subscriber::fmt().with_ansi(false).with_writer(&LOGS).finish();
    let _context = tracing::subscriber::set_default(subscriber);

    for path in ["/docs/", "/docs/openapi.json"] {
        let response = router
            .clone()
            .oneshot(Request::builder().uri(path).body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(response.status(), 200);
    }
    let logs = LOGS.lock().unwrap();
    let logs = std::str::from_utf8(&logs).unwrap();
    assert!(logs.contains("GET /docs/ 200"));
    assert!(logs.contains("GET /docs/openapi.json 200"));
}
