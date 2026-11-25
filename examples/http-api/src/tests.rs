use std::{net::Ipv4Addr, time::Duration};

use arcadia_framework::{
    Module,
    http::{request_metadata::RequestMetadata, response::ResponseContext},
};
use axum::http::{Method, Request, StatusCode};
use serde_json::json;

use crate::{app_module::AppModule, config};

#[test]
fn configures_the_custom_envelopes_and_request_headers() {
    let metadata = config::request_metadata();
    assert_eq!(metadata.request_id.unwrap().header, "x-request-id");
    assert_eq!(metadata.client_ip.unwrap().response_header.unwrap(), "x-client-ip");

    let formatting = config::response_formatting();
    let context = ResponseContext {
        request: RequestMetadata {
            request_id: Some("demo".into()),
            client_ip: Some(Ipv4Addr::LOCALHOST.into()),
            language: Some("ru".into()),
            method: Method::GET,
            path: "/".into(),
        },
        status: StatusCode::OK,
        elapsed: Duration::from_millis(7),
    };
    let success = formatting.success.unwrap()(&context, json!({"value": 1}));
    let keys = success.as_object().unwrap().keys().map(String::as_str).collect::<Vec<_>>();
    assert_eq!(
        keys,
        ["requestId", "clientIp", "language", "path", "method", "status", "duration", "data"]
    );
    assert_eq!(success["requestId"], "demo");
    assert_eq!(success["duration"], "7.00 ms");
    assert_eq!(success["data"]["value"], 1);

    let error = formatting.error.unwrap()(&context, json!({"message": "Invalid request"}));
    assert_eq!(error["requestId"], "demo");
    assert!(error.get("request").is_none());
    assert_eq!(error["error"]["message"], "Invalid request");
}

#[tokio::test]
async fn swagger_configuration_describes_the_demo_endpoints() {
    let options = config::swagger();
    let patch = options.patch_document_on_request.unwrap();
    let request = Request::new(()).into_parts().0;
    let document = patch(request, AppModule::openapi()).await;

    assert_eq!(document.info.title, "Arcadia HTTP example");
    for path in ["/", "/messages", "/messages/{id}", "/errors/{status}"] {
        assert!(document.paths.paths.contains_key(path));
    }
    let schemas = document.components.unwrap().schemas;
    let schemas = serde_json::to_value(schemas).unwrap();
    assert!(schemas["RequestDetails"]["properties"].get("requestId").is_some());
    for (schema, payload) in [("SuccessEnvelope", "data"), ("ErrorEnvelope", "error")] {
        let parts = schemas[schema]["allOf"].as_array().unwrap();
        assert!(parts.iter().any(|part| part["$ref"] == "#/components/schemas/RequestDetails"));
        assert!(parts.iter().any(|part| part["properties"].get(payload).is_some()));
        assert!(parts.iter().all(|part| part["properties"].get("request").is_none()));
    }
}
