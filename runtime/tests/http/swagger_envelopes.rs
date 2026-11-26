use std::sync::Arc;

use arcadia_framework::{
    ApplicationFactory,
    http::{
        response::{ResponseEnvelopeSchema, ResponseFormatting, ResponseSchemas},
        swagger::SwaggerOptions,
    },
};
use serde_json::{Value, json};
use utoipa::openapi::{
    OpenApi,
    schema::{ObjectBuilder, Type},
};

use super::{RootModule, get, logs};

fn document() -> OpenApi {
    serde_json::from_value(json!({
        "openapi": "3.1.0",
        "info": {"title": "Responses", "version": "1"},
        "paths": {
            "/messages": {
                "get": {"responses": {
                    "200": {"description": "OK", "content": {"application/json": {"schema": {"type": "string"}}}},
                    "204": {"description": "Empty"},
                    "404": {"description": "Missing", "content": {"application/json": {"schema": {"type": "string"}}}}
                }},
                "head": {"responses": {"200": {"description": "Headers"}}}
            }
        }
    })).unwrap()
}

#[tokio::test]
async fn documents_default_response_formatters_regardless_of_builder_order() {
    logs::init_log();
    let router = ApplicationFactory::create(RootModule)
        .swagger(document())
        .response_formatting(ResponseFormatting::envelopes())
        .into_router();
    let (_, body) = get(&router, "/docs/openapi.json").await;
    let doc: Value = serde_json::from_str(&body).unwrap();
    let responses = &doc["paths"]["/messages"]["get"]["responses"];
    let schema = |status: &str| &responses[status]["content"]["application/json"]["schema"];
    assert_eq!(schema("200")["properties"]["data"]["type"], "string");
    assert!(schema("200")["properties"]["meta"]["properties"].get("requestId").is_some());
    assert_eq!(schema("404")["properties"]["error"]["type"], "string");
    assert_eq!(responses.as_object().unwrap().len(), 3);
    assert!(responses.get("default").is_none());
    assert!(responses["204"].get("content").is_none());
    assert!(doc["paths"]["/messages"]["head"]["responses"].get("default").is_none());
}

#[tokio::test]
async fn documents_custom_flattened_schemas_for_yaml_and_embedded_ui() {
    logs::init_log();
    for yaml in [false, true] {
        let formatting = ResponseFormatting {
            success: Some(Arc::new(|_, data| json!({"trace": "example", "result": data}))),
            schemas: ResponseSchemas {
                success: Some(ResponseEnvelopeSchema::flattened(
                    "result",
                    ObjectBuilder::new()
                        .property("trace", ObjectBuilder::new().schema_type(Type::String)),
                )),
                ..ResponseSchemas::default()
            },
            ..ResponseFormatting::default()
        };
        let options =
            SwaggerOptions { raw_json: false, raw_yaml: yaml, ..SwaggerOptions::default() };
        let router = ApplicationFactory::create(RootModule)
            .response_formatting(formatting)
            .swagger_with(document(), options)
            .unwrap()
            .into_router();
        let path = if yaml { "/docs/openapi.yaml" } else { "/docs/" };
        let (status, body) = get(&router, path).await;
        assert_eq!(status, 200);
        for property in ["allOf", "trace", "result"] {
            assert!(body.contains(property));
        }
    }
}
