use arcadia_framework::{
    ApplicationFactory, HttpException, Module,
    http::{HttpResult, response::ResponseFormatting},
};
use arcadia_macros::{controller, injectable, module};
use axum::{Json, Router, http::StatusCode};
use serde::Serialize;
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
    #[utoipa::path(description = "Returns the list of items.", responses(
        (preset::Ok<ItemList>, link = "getItemHeaders"),
        preset::BadRequest,
        preset::BadGateway,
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
