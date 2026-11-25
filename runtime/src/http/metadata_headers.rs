use axum::http::{HeaderMap, HeaderName, HeaderValue, header};

pub(super) fn write_metadata_header(
    headers: &mut HeaderMap, name: &HeaderName, value: HeaderValue,
) {
    // Only extension headers and well-known metadata headers may be set by these options.
    if name.as_str().starts_with("x-") || matches!(name.as_str(), "request-id" | "content-language")
    {
        headers.insert(name.clone(), value);
        prevent_metadata_caching(headers);
    }
}

pub(super) fn prevent_metadata_caching(headers: &mut HeaderMap) {
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("private, no-store"));
}
