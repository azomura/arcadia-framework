#[path = "swagger_document_urls.rs"]
mod document_urls;
#[path = "swagger_envelopes.rs"]
mod envelopes;

use arcadia_framework::{ApplicationFactory, Module, http::swagger::SwaggerOptions};
use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode},
};
use tower::ServiceExt;

use super::{RootModule, logs};

async fn get(router: &Router, path: &str) -> (StatusCode, String) {
    let request = Request::builder().uri(path).body(Body::empty()).unwrap();
    let response = router.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let body = to_bytes(response.into_body(), 8 * 1024 * 1024).await.unwrap();
    (status, String::from_utf8(body.to_vec()).unwrap())
}

#[tokio::test]
async fn serves_only_ui_and_json_by_default() {
    logs::init_log();
    let router =
        ApplicationFactory::create(RootModule).swagger(RootModule::openapi()).into_router();
    for path in ["/docs", "/docs/"] {
        let (status, html) = get(&router, path).await;
        assert_eq!(status, 200);
        assert!(html.contains("SwaggerUIBundle(configured)"));
        assert!(html.contains("\"displayRequestDuration\":true"));
    }
    assert_eq!(get(&router, "/docs/openapi.json").await.0, 200);
    for file in [
        "index.html",
        "swagger-ui.css",
        "swagger-ui-bundle.js",
        "swagger-initializer.js",
        "openapi.yaml",
        "oauth2-redirect.html",
    ] {
        assert_eq!(get(&router, &format!("/docs/{file}")).await.0, 404);
    }
}

#[tokio::test]
async fn serves_custom_routes_styles_and_a_patched_document() {
    logs::init_log();
    let options = SwaggerOptions {
        path: "/reference".into(),
        global_prefix: "/v1".into(),
        raw_json: false,
        raw_yaml: true,
        yaml_document_url: Some("/schema.yaml".into()),
        custom_site_title: "Example <API>".into(),
        custom_css: ".swagger-ui{background:pink}".into(),
        custom_js: vec!["window.arcadiaConfigureSwagger = (settings) => settings;".into()],
        explorer: true,
        ..SwaggerOptions::default()
    }
    .patch_document(|request, mut document| async move {
        document.info.title = request.uri.path().to_owned();
        document
    });
    let router = ApplicationFactory::create(RootModule)
        .swagger_with(RootModule::openapi(), options)
        .unwrap()
        .into_router();
    let (status, html) = get(&router, "/v1/reference/").await;
    assert_eq!(status, 200);
    assert!(html.contains("<title>Example &lt;API&gt;</title>"));
    assert!(html.contains(".swagger-ui{background:pink}"));
    assert!(html.contains("\"url\":\"/v1/schema.yaml\""));
    assert_eq!(get(&router, "/v1/reference/openapi.json").await.0, 404);
    let (status, yaml) = get(&router, "/v1/schema.yaml").await;
    assert_eq!(status, 200);
    assert!(yaml.contains("title: /v1/schema.yaml"));
}

#[tokio::test]
async fn can_embed_the_document_without_exposing_raw_routes() {
    logs::init_log();
    let options = SwaggerOptions { raw_json: false, ..Default::default() };
    let router = ApplicationFactory::create(RootModule)
        .swagger_with(RootModule::openapi(), options)
        .unwrap()
        .into_router();
    let (status, html) = get(&router, "/docs/").await;
    assert_eq!(status, 200);
    assert!(html.contains("\"spec\":{"));
    assert!(html.contains("\"openapi\":\"3.1.0\""));
    assert_eq!(get(&router, "/docs/openapi.json").await.0, 404);
}
