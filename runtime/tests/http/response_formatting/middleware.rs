use arcadia_framework::{
    Application, MiddlewareOptions, Module,
    http::{
        HttpPipeline, HttpResult, Middleware,
        request_metadata::{RequestIdOptions, RequestMetadataOptions},
    },
};
use axum::{
    Router,
    http::{HeaderValue, Method},
    middleware::map_response,
    response::Response,
};

use super::{Fixture, application, request, send};

struct PipelineHeader;

impl Middleware for PipelineHeader {
    fn after(&self, response: &mut Response) -> HttpResult<()> {
        response.headers_mut().insert("x-layer-order", HeaderValue::from_static("pipeline"));
        Ok(())
    }
}

fn metadata() -> RequestMetadataOptions {
    RequestMetadataOptions { request_id: Some(RequestIdOptions::default()), ..Default::default() }
}

fn pipeline() -> HttpPipeline {
    HttpPipeline::new().middleware(PipelineHeader)
}

fn layer(router: Router) -> Router {
    router.layer(map_response(|mut response: Response| async move {
        assert_eq!(response.headers()["x-layer-order"], "pipeline");
        response.headers_mut().insert("x-layer-order", HeaderValue::from_static("router"));
        response
    }))
}

#[tokio::test]
async fn grouped_middleware_matches_the_individual_application_methods() {
    let options = MiddlewareOptions::new()
        .request_metadata(metadata())
        .pipeline(pipeline())
        .configure_router(layer);
    let direct = application().swagger(Fixture::openapi()).middleware(options).into_router();
    let mapped = application()
        .swagger_with(Fixture::openapi(), Default::default())
        .map(|app: Application| {
            app.request_metadata(metadata()).pipeline(pipeline()).configure_router(layer)
        })
        .unwrap()
        .into_router();

    for router in [&direct, &mapped] {
        for (path, expected) in [("/", 200), ("/missing", 404), ("/docs/openapi.json", 200)] {
            let response = send(router, request(Method::GET, path)).await;
            assert_eq!(response.status(), expected);
            assert_eq!(response.headers()["x-layer-order"], "router");
            assert!(response.headers().contains_key("x-request-id"));
        }
    }
}
