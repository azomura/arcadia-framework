use std::{io, sync::Arc};

use axum::{Router, body::Bytes, middleware, response::Response, routing::get};
use utoipa::openapi::OpenApi;

use super::{
    SwaggerOptions,
    assets::{self, Assets},
    page,
    paths::Paths,
};

#[path = "response.rs"]
mod response;

use response::{html_response, json_document, ui_page, yaml_document};

struct Docs {
    options: SwaggerOptions,
    document: OpenApi,
    page: Page,
}

enum Page {
    Disabled,
    Static(Bytes),
    Embedded(Assets, Option<String>),
}

pub(crate) fn router(
    document: OpenApi, options: SwaggerOptions,
) -> io::Result<(Router, Option<String>)> {
    let paths = Paths::new(&options)?;
    let page = build_page(&options, &paths, &document)?;
    let mut router = Router::new();
    if let Some(path) = paths.oauth {
        let html =
            Bytes::from(assets::read(options.custom_ui_path.as_deref(), "oauth2-redirect.html")?);
        router = router.route(&path, get(move || async move { html_response(html) }));
    }
    if let Some(path) = paths.json {
        router = router.route(&path, get(json_document));
    }
    if let Some(path) = paths.yaml {
        router = router.route(&path, get(yaml_document));
    }
    for path in [&paths.ui, &paths.ui_slash].into_iter().flatten() {
        router = router.route(path, get(ui_page));
    }

    let ui_path = paths.ui_slash.or(paths.ui);
    let router = router.layer(middleware::map_response(|mut response: Response| async move {
        response.extensions_mut().insert(super::super::response::PreserveResponse);
        response
    }));
    Ok((router.with_state(Arc::new(Docs { options, document, page })), ui_path))
}

fn build_page(options: &SwaggerOptions, paths: &Paths, document: &OpenApi) -> io::Result<Page> {
    if !options.ui {
        return Ok(Page::Disabled);
    }

    let assets = Assets::load(options.custom_ui_path.as_deref())?;
    let url = options.swagger_url.as_deref().or(paths.json.as_deref()).or(paths.yaml.as_deref());
    let oauth = paths.oauth.as_deref();
    let custom_source = ["url", "urls", "spec", "configUrl"]
        .iter()
        .any(|key| options.swagger_options.contains_key(*key));
    if url.is_none() && !custom_source && options.patch_document_on_request.is_some() {
        return Ok(Page::Embedded(assets, paths.oauth.clone()));
    }

    let inline = (url.is_none() && !custom_source).then_some(document);
    Ok(Page::Static(Bytes::from(page::render(options, &assets, url, oauth, inline))))
}
