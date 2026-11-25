use std::sync::Arc;

use axum::{
    Json,
    body::Bytes,
    extract::{Request, State},
    http::{StatusCode, header},
    response::{IntoResponse, Response},
};
use utoipa::openapi::OpenApi;

use super::{Docs, Page, page};

async fn document(state: &Docs, request: Request) -> OpenApi {
    let document = state.document.clone();
    match &state.options.patch_document_on_request {
        Some(patch) => patch(request.into_parts().0, document).await,
        None => document,
    }
}

pub(super) async fn ui_page(State(state): State<Arc<Docs>>, request: Request) -> Response {
    match &state.page {
        Page::Disabled => StatusCode::NOT_FOUND.into_response(),
        Page::Static(html) => html_response(html.clone()),
        Page::Embedded(assets, oauth) => {
            let document = document(&state, request).await;
            let page =
                page::render(&state.options, assets, None, oauth.as_deref(), Some(&document));
            html_response(Bytes::from(page))
        }
    }
}

pub(super) async fn json_document(State(state): State<Arc<Docs>>, request: Request) -> Response {
    ([(header::CACHE_CONTROL, "no-store")], Json(document(&state, request).await)).into_response()
}

pub(super) async fn yaml_document(State(state): State<Arc<Docs>>, request: Request) -> Response {
    match document(&state, request).await.to_yaml() {
        Ok(yaml) => (
            [(header::CONTENT_TYPE, "application/yaml"), (header::CACHE_CONTROL, "no-store")],
            yaml,
        )
            .into_response(),
        Err(error) => {
            tracing::error!(error = %error, "Failed to serialize OpenAPI YAML");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}

pub(super) fn html_response(html: Bytes) -> Response {
    (
        [(header::CONTENT_TYPE, "text/html; charset=utf-8"), (header::CACHE_CONTROL, "no-store")],
        html,
    )
        .into_response()
}
