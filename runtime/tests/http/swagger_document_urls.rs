use arcadia_framework::{ApplicationFactory, Module, http::swagger::SwaggerOptions};
use axum::Router;

use super::{RootModule, get, logs};

fn router(options: SwaggerOptions) -> Router {
    logs::init_log();
    ApplicationFactory::create(RootModule)
        .swagger_with(RootModule::openapi(), options)
        .unwrap()
        .into_router()
}

#[tokio::test]
async fn custom_yaml_url_is_served_and_selected_over_the_default_json_url() {
    for yaml_path in ["/schema.yaml", "/schema.yml"] {
        let router = router(SwaggerOptions {
            global_prefix: "/v1".into(),
            yaml_document_url: Some(yaml_path.into()),
            ..Default::default()
        });
        let yaml_url = format!("/v1{yaml_path}");
        let (status, html) = get(&router, "/v1/docs/").await;
        assert_eq!(status, 200);
        assert!(html.contains(&format!("\"url\":\"{yaml_url}\"")));
        assert!(!html.contains("\"url\":\"/v1/docs/openapi.json\""));
        let (status, yaml) = get(&router, &yaml_url).await;
        assert_eq!(status, 200);
        assert!(yaml.contains("openapi: 3.1.0"));
        assert_eq!(get(&router, "/v1/docs/openapi.json").await.0, 200);
    }
}

#[tokio::test]
async fn uses_explicit_swagger_url_then_custom_json_when_both_formats_have_custom_urls() {
    let external = "https://example.com/openapi.yaml";
    for override_url in [None, Some(external)] {
        let router = router(SwaggerOptions {
            json_document_url: Some("/schema.json".into()),
            yaml_document_url: Some("/schema.yaml".into()),
            swagger_url: override_url.map(str::to_owned),
            ..Default::default()
        });
        let (_, html) = get(&router, "/docs/").await;
        let selected = override_url.unwrap_or("/schema.json");
        assert!(html.contains(&format!("\"url\":\"{selected}\"")));
        assert_eq!(get(&router, "/schema.json").await.0, 200);
        assert_eq!(get(&router, "/schema.yaml").await.0, 200);
    }
}
