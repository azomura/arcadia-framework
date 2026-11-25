use std::fmt::Write;

use serde_json::{Value, json};
use utoipa::openapi::OpenApi;

use super::{
    SwaggerOptions,
    assets::{Assets, trim_source_map},
};

pub(super) fn render(
    options: &SwaggerOptions, assets: &Assets, url: Option<&str>, oauth: Option<&str>,
    inline: Option<&OpenApi>,
) -> String {
    let title = escape_html(&options.custom_site_title);
    let mut html = format!(
        "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"><title>{title}</title>"
    );
    let favicon = options.custom_favicon.as_deref().unwrap_or("data:,");
    let _ = write!(html, "<link rel=\"icon\" href=\"{}\">", escape_html(favicon));
    html.push_str("<style>");
    html.push_str(trim_source_map(&assets.css));
    if !options.explorer {
        html.push_str(".swagger-ui .topbar .download-url-wrapper{display:none}");
    }
    html.push_str("</style>");
    for url in &options.custom_css_urls {
        let _ = write!(html, "<link rel=\"stylesheet\" href=\"{}\">", escape_html(url));
    }
    let _ = write!(html, "<style>{}</style>", options.custom_css);
    html.push_str(&options.custom_head);
    html.push_str("</head><body><div id=\"swagger-ui\"></div>");
    html.push_str(&options.custom_body);
    script(&mut html, trim_source_map(&assets.bundle));
    script(&mut html, trim_source_map(&assets.preset));
    for url in &options.custom_js_urls {
        let _ = write!(html, "<script src=\"{}\"></script>", escape_html(url));
    }
    for custom in &options.custom_js {
        script(&mut html, custom);
    }

    let mut config = json!({
        "dom_id": "#swagger-ui", "deepLinking": true, "validatorUrl": null,
        "displayRequestDuration": true, "layout": "StandaloneLayout"
    });
    let target = config.as_object_mut().expect("Swagger defaults are an object");
    if let Some(url) = url {
        target.insert("url".into(), json!(url));
    }
    if let Some(document) = inline {
        target.insert("spec".into(), json!(document));
    }
    if let Some(oauth) = oauth {
        target.insert("oauth2RedirectUrl".into(), json!(oauth));
    }
    target.extend(options.swagger_options.clone());
    let config = script_json(&config);
    let oauth_options = script_json(&json!(options.oauth_options));
    script(
        &mut html,
        &format!(
            r#"
(() => {{
const options = {config};
if (options.oauth2RedirectUrl) {{
    options.oauth2RedirectUrl = new URL(options.oauth2RedirectUrl, window.location.href).href;
}}
options.presets = [SwaggerUIBundle.presets.apis, SwaggerUIStandalonePreset];
const customize = window.arcadiaConfigureSwagger;
const configured = typeof customize === "function" ? customize(options) || options : options;
{}
if (configured.displayRequestDuration) {{
    configured.plugins = [...(configured.plugins || []), requestTiming];
    observeDurations();
}}
window.ui = SwaggerUIBundle(configured);
window.ui.initOAuth({oauth_options});

}})();
"#,
            include_str!("duration.js")
        ),
    );
    html.push_str("</body></html>");
    html
}

fn script(html: &mut String, js: &str) {
    let _ = write!(html, "<script>{}</script>", js.replace("</script", "<\\/script"));
}

fn script_json(value: &Value) -> String {
    value.to_string().replace('<', "\\u003c").replace('>', "\\u003e").replace('&', "\\u0026")
}

fn escape_html(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}
