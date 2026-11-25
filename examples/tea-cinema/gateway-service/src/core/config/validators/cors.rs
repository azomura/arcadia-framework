use tower_http::cors::{AllowHeaders, AllowMethods, CorsLayer};

use super::super::GatewayConfig;

pub fn get_cors_config(config: &GatewayConfig) -> CorsLayer {
    CorsLayer::new()
        .allow_origin(config.origins.clone())
        .allow_credentials(true)
        .allow_methods(AllowMethods::mirror_request())
        .allow_headers(AllowHeaders::mirror_request())
}
