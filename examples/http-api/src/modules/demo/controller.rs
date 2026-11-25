use arcadia_framework::{HttpException, http::PathParams};
use arcadia_macros::{controller, injectable};
use axum::{Json, http::StatusCode};
use serde_json::{Value, json};

use crate::config::{ErrorEnvelope, SuccessEnvelope};

#[derive(Clone)]
pub(super) struct DemoController;

#[injectable]
impl DemoController {
    fn new() -> Self {
        Self
    }
}

#[controller(path = "/", tag = "HTTP responses")]
impl DemoController {
    #[get("/")]
    #[utoipa::path(
        summary = "Return a JSON response",
        responses((status = 200, body = SuccessEnvelope))
    )]
    async fn hello(&self) -> Json<Value> {
        Json(json!({"message": "Hello world"}))
    }

    #[post("/messages")]
    #[utoipa::path(summary = "Return a created response", responses((status = 201, body = SuccessEnvelope)))]
    async fn create(&self) -> (StatusCode, Json<Value>) {
        (StatusCode::CREATED, Json(json!({"id": 1, "message": "Created"})))
    }

    #[delete("/messages/{id}")]
    #[utoipa::path(summary = "Return an empty response", params(("id" = u64, Path)),
        responses((status = 204, description = "Metadata is available in the response headers"))
    )]
    async fn remove(&self, PathParams(_): PathParams<u64>) -> StatusCode {
        StatusCode::NO_CONTENT
    }

    #[get("/errors/{status}")]
    #[utoipa::path(
        summary = "Return a sample client or server error",
        params(("status" = u16, Path)),
        responses(
            (status = 400, body = ErrorEnvelope), (status = 403, body = ErrorEnvelope),
            (status = 404, body = ErrorEnvelope), (status = 500, body = ErrorEnvelope)
        )
    )]
    async fn error(&self, PathParams(status): PathParams<u16>) -> HttpException {
        match status {
            403 => HttpException::forbidden("Forbidden"),
            404 => HttpException::new(StatusCode::NOT_FOUND, "not_found", "Message not found"),
            500 => HttpException::new(
                StatusCode::INTERNAL_SERVER_ERROR,
                "internal_error",
                "Internal server error",
            ),
            _ => HttpException::bad_request("Invalid request"),
        }
    }
}
