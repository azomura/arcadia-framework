use arcadia_framework::http::swagger::SwaggerOptions;
use utoipa::openapi::OpenApi;

pub fn configure_swagger(mut document: OpenApi) -> (OpenApi, SwaggerOptions) {
    document.info.title = "TeaCinema API".into();
    document.info.version = env!("CARGO_PKG_VERSION").into();
    let options = SwaggerOptions {
        custom_site_title: "TeaCinema API".into(),
        custom_css: ".swagger-ui .topbar { background: #172841; }".into(),
        swagger_options: [
            ("docExpansion".into(), "list".into()),
            ("displayOperationId".into(), true.into()),
        ]
        .into_iter()
        .collect(),
        ..SwaggerOptions::default()
    };
    (document, options)
}
