use arcadia_framework::{
    ApplicationFactory, HttpException, Module,
    http::{HttpResult, response::ResponseFormatting},
};
use arcadia_macros::{controller, injectable, module};
use axum::{
    Json, Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode},
};
use serde::Serialize;
use serde_json::Value;
use tower::ServiceExt;
use utoipa::ToSchema;

#[derive(Serialize, ToSchema)]
struct Item {
    id: u32,
}

#[derive(Serialize, ToSchema)]
struct ItemList {
    items: Vec<Item>,
}

#[derive(Clone, Default)]
struct PresetController;

#[injectable]
impl PresetController {
    fn new() -> Self {
        Self
    }
}

#[controller]
impl PresetController {
    #[get("/items")]
    #[utoipa::path(operation_id = "getItems", description = "Returns the list of items.", responses(
        (preset::Ok<ItemList>, link = "getItemHeaders"),
        preset::BadRequest,
        (preset::BadGateway),
        preset::Conflict<Item>,
        (preset::Forbidden,
            example = json!({"error": "item_private", "message": "This item is private."}),
            links(("headers" = (
                operation_id = "getItemHeaders",
                description = "Read the response headers."
            )))
        ),
        (status = 304, description = "Unchanged"),
        (status = "default", description = "A documented fallback", body = Item),
    ))]
    fn items(&self) -> HttpResult<Json<ItemList>> {
        Err(HttpException::bad_request("Invalid filter"))
    }

    #[delete("/items")]
    #[utoipa::path(responses(preset::NoContent, preset::ResetContent, preset::PartialContent<Item>))]
    fn delete(&self) -> StatusCode {
        StatusCode::NO_CONTENT
    }

    #[head("/items")]
    #[utoipa::path(
        operation_id = "getItemHeaders",
        description = "Returns the headers for the list of items.",
        responses(preset::Ok, preset::BadRequest)
    )]
    fn headers(&self) -> StatusCode {
        StatusCode::OK
    }
}

#[module(controllers(PresetController))]
struct PresetModule {}

pub(super) fn router(formatting: ResponseFormatting) -> Router {
    super::super::logs::init_log();
    ApplicationFactory::create(PresetModule {})
        .swagger(PresetModule::openapi())
        .response_formatting(formatting)
        .into_router()
}

pub(super) async fn get_json(router: &Router, path: &str) -> Value {
    let request = Request::builder().uri(path).body(Body::empty()).unwrap();
    let response = router.clone().oneshot(request).await.unwrap();
    serde_json::from_slice(&to_bytes(response.into_body(), usize::MAX).await.unwrap()).unwrap()
}
