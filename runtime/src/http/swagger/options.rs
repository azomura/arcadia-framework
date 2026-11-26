use std::{future::Future, path::PathBuf, pin::Pin, sync::Arc};

use axum::http::request::Parts;
use serde_json::{Map, Value};
use utoipa::openapi::OpenApi;

type PatchedDocument = Pin<Box<dyn Future<Output = OpenApi> + Send>>;
pub type DocumentPatch = Arc<dyn Fn(Parts, OpenApi) -> PatchedDocument + Send + Sync>;

/// Routes, presentation, and Swagger UI settings for an OpenAPI document.
pub struct SwaggerOptions {
    pub path: String,
    pub global_prefix: String,
    pub ui: bool,
    pub raw_json: bool,
    /// Publish YAML at the default route. Setting `yaml_document_url` also publishes YAML.
    pub raw_yaml: bool,
    pub json_document_url: Option<String>,
    pub yaml_document_url: Option<String>,
    pub swagger_url: Option<String>,
    pub explorer: bool,
    /// Serialized Swagger UI options. Use custom scripts for JavaScript functions or plugins.
    pub swagger_options: Map<String, Value>,
    pub custom_site_title: String,
    pub custom_favicon: Option<String>,
    pub custom_css: String,
    pub custom_css_urls: Vec<String>,
    pub custom_js_urls: Vec<String>,
    pub custom_js: Vec<String>,
    pub custom_ui_path: Option<PathBuf>,
    pub custom_head: String,
    pub custom_body: String,
    /// Publish the OAuth redirect page and set its URL automatically for Swagger UI.
    pub oauth_redirect: bool,
    pub oauth_options: Map<String, Value>,
    pub patch_document_on_request: Option<DocumentPatch>,
}

impl Default for SwaggerOptions {
    fn default() -> Self {
        Self {
            path: "/docs".into(),
            global_prefix: String::new(),
            ui: true,
            raw_json: true,
            raw_yaml: false,
            json_document_url: None,
            yaml_document_url: None,
            swagger_url: None,
            explorer: false,
            swagger_options: Map::new(),
            custom_site_title: "Swagger UI".into(),
            custom_favicon: None,
            custom_css: String::new(),
            custom_css_urls: Vec::new(),
            custom_js_urls: Vec::new(),
            custom_js: Vec::new(),
            custom_ui_path: None,
            custom_head: String::new(),
            custom_body: String::new(),
            oauth_redirect: false,
            oauth_options: Map::new(),
            patch_document_on_request: None,
        }
    }
}

impl SwaggerOptions {
    pub fn patch_document<F, Fut>(mut self, patch: F) -> Self
    where
        F: Fn(Parts, OpenApi) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = OpenApi> + Send + 'static,
    {
        self.patch_document_on_request =
            Some(Arc::new(move |parts, document| Box::pin(patch(parts, document))));
        self
    }
}
