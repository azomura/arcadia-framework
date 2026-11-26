use std::io;

use super::SwaggerOptions;

pub(super) struct Paths {
    pub ui: Option<String>,
    pub ui_slash: Option<String>,
    pub json: Option<String>,
    pub yaml: Option<String>,
    pub oauth: Option<String>,
}

impl Paths {
    pub fn new(options: &SwaggerOptions) -> io::Result<Self> {
        let prefix = options.global_prefix.trim_end_matches('/');
        let path = options.path.trim_end_matches('/');
        let base = route_path(prefix, path)?;
        let paths = Self {
            ui: options.ui.then_some(base.clone()),
            ui_slash: (options.ui && base != "/").then(|| format!("{base}/")),
            json: document_path(
                options.raw_json,
                options.json_document_url.as_deref(),
                prefix,
                path,
                "json",
            )?,
            yaml: document_path(
                options.raw_yaml || options.yaml_document_url.is_some(),
                options.yaml_document_url.as_deref(),
                prefix,
                path,
                "yaml",
            )?,
            oauth: (options.ui && options.oauth_redirect)
                .then(|| format!("{}/oauth2-redirect.html", base.trim_end_matches('/'))),
        };

        let mut active = [&paths.ui, &paths.ui_slash, &paths.json, &paths.yaml, &paths.oauth]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>();
        active.sort_unstable();
        if active.windows(2).any(|pair| pair[0] == pair[1]) {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "duplicate Swagger route"));
        }
        Ok(paths)
    }

    pub fn document_url<'a>(&'a self, options: &'a SwaggerOptions) -> Option<&'a str> {
        let json = self.json.as_deref();
        let yaml = self.yaml.as_deref();
        options
            .swagger_url
            .as_deref()
            .or_else(|| json.filter(|_| options.json_document_url.is_some()))
            .or_else(|| yaml.filter(|_| options.yaml_document_url.is_some()))
            .or(json)
            .or(yaml)
    }
}

fn document_path(
    enabled: bool, configured: Option<&str>, prefix: &str, path: &str, extension: &str,
) -> io::Result<Option<String>> {
    if !enabled {
        return Ok(None);
    }
    let default = format!("{path}/openapi.{extension}");
    route_path(prefix, configured.unwrap_or(&default)).map(Some)
}

fn route_path(prefix: &str, path: &str) -> io::Result<String> {
    let valid = |value: &str| {
        value.starts_with('/')
            && !value.contains(['{', '}', '*', '?', '#', '\\'])
            && !value.chars().any(char::is_whitespace)
    };
    if (!prefix.is_empty() && !valid(prefix)) || (!path.is_empty() && !valid(path)) {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "invalid Swagger route path"));
    }
    let route = format!("{prefix}{path}");
    Ok(if route.is_empty() { "/".into() } else { route })
}
