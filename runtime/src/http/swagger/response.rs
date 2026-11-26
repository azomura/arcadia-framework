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
use crate::http::{response::ResponseLayer, swagger::envelopes};

async fn document(state: &Docs, request: Request) -> OpenApi {
    let mut document = state.document.clone();
    if let Some(layer) = request.extensions().get::<Arc<ResponseLayer>>() {
        envelopes::describe(&mut document, &layer.formatting);
    }
    match &state.options.patch_document_on_request {
        Some(patch) => patch(request.into_parts().0, document).await,
        None => document,
    }
}

pub(super) async fn ui_page(State(state): State<Arc<Docs>>, request: Request) -> Response {
    match &state.page {
        Page::Disabled => StatusCode::NOT_FOUND.into_response(),
        Page::Static(html) => html_response(html.clone()),
        Page::Embedded(assets, oauth, cached) => {
            let render = || async {
                let document = document(&state, request).await;
                Bytes::from(page::render(
                    &state.options,
                    assets,
                    None,
                    oauth.as_deref(),
                    Some(&document),
                ))
            };
            let html = if state.options.patch_document_on_request.is_none() {
                cached.get_or_init(render).await.clone()
            } else {
                render().await
            };
            html_response(html)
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
