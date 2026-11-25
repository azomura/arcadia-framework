use std::{io, path::Path, sync::Arc};

pub(super) struct Assets {
    pub css: String,
    pub bundle: String,
    pub preset: String,
}

impl Assets {
    pub fn load(custom: Option<&Path>) -> io::Result<Self> {
        Ok(Self {
            css: read(custom, "swagger-ui.css")?,
            bundle: read(custom, "swagger-ui-bundle.js")?,
            preset: read(custom, "swagger-ui-standalone-preset.js")?,
        })
    }
}

pub(super) fn read(custom: Option<&Path>, name: &str) -> io::Result<String> {
    if let Some(directory) = custom {
        return std::fs::read_to_string(directory.join(name));
    }

    let config = Arc::default();
    let asset = utoipa_swagger_ui::serve(name, config)
        .map_err(|error| io::Error::other(error.to_string()))?
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, name))?;
    String::from_utf8(asset.bytes.into_owned()).map_err(io::Error::other)
}

pub(super) fn trim_source_map(source: &str) -> &str {
    source
        .trim_end()
        .rsplit_once("\n//# sourceMappingURL=")
        .or_else(|| source.trim_end().rsplit_once("\n/*# sourceMappingURL="))
        .map_or(source, |(code, _)| code)
}
