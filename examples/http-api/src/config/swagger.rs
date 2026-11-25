use arcadia_framework::http::swagger::SwaggerOptions;

pub fn swagger() -> SwaggerOptions {
    SwaggerOptions {
        custom_site_title: "Arcadia HTTP example".into(),
        swagger_options: [("tryItOutEnabled".into(), true.into())].into_iter().collect(),
        ..SwaggerOptions::default()
    }
    .patch_document(|_, mut document| async move {
        document.info.title = "Arcadia HTTP example".into();
        document.info.version = env!("CARGO_PKG_VERSION").into();
        document
    })
}
