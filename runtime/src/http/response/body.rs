use axum::{
    Json,
    body::{Body, HttpBody, to_bytes},
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use serde_json::{Value, json};

use super::{ResponseContext, ResponseFormatter};

pub(super) async fn format(
    response: Response, context: &ResponseContext, formatter: &ResponseFormatter, limit: usize,
) -> Response {
    let headers = response.headers();
    if response.status() == StatusCode::PARTIAL_CONTENT
        || headers.contains_key(header::CONTENT_ENCODING)
        || headers.contains_key(header::CONTENT_RANGE)
        || headers.contains_key(header::CONTENT_DISPOSITION)
        || headers.contains_key(header::TRAILER)
    {
        return response;
    }

    let Some(length) = response.body().size_hint().exact().filter(|length| *length <= limit as u64)
    else {
        return response;
    };
    let error = context.status.is_client_error() || context.status.is_server_error();
    let media_type = headers
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split(';').next())
        .map(str::trim);
    let json = media_type.is_some_and(is_json);
    let text = error && media_type.is_some_and(|media| media.eq_ignore_ascii_case("text/plain"));
    if !(json || text || error && length == 0) {
        return response;
    }

    let (mut parts, body) = response.into_parts();
    let bytes = match to_bytes(body, limit).await {
        Ok(bytes) => bytes,
        Err(error) => {
            tracing::error!(error = %error, "Failed to read response for formatting");
            return (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": "internal_error"})))
                .into_response();
        }
    };

    let data = if bytes.is_empty() && error {
        let message = context.status.canonical_reason().unwrap_or("Request failed");
        Some(json!({"message": message}))
    } else if bytes.is_empty() {
        Some(Value::Null)
    } else if json {
        serde_json::from_slice(&bytes).ok()
    } else {
        std::str::from_utf8(&bytes).ok().map(|message| json!({"message": message}))
    };
    let Some(data) = data else {
        return Response::from_parts(parts, Body::from(bytes));
    };

    for name in [
        "content-length",
        "etag",
        "content-md5",
        "digest",
        "content-digest",
        "repr-digest",
        "accept-ranges",
        "last-modified",
        "trailer",
    ] {
        parts.headers.remove(name);
    }
    parts.headers.insert(header::CONTENT_TYPE, HeaderValue::from_static("application/json"));
    super::super::prevent_metadata_caching(&mut parts.headers);
    let body = serde_json::to_vec(&formatter(context, data))
        .expect("serializing a JSON value into memory cannot fail");
    Response::from_parts(parts, Body::from(body))
}

fn is_json(media_type: &str) -> bool {
    const PREFIX: &[u8] = b"application/";
    const SUFFIX: &[u8] = b"+json";

    let media_type = media_type.as_bytes();
    media_type.eq_ignore_ascii_case(b"application/json")
        || (media_type.len() >= PREFIX.len() + SUFFIX.len()
            && media_type[..PREFIX.len()].eq_ignore_ascii_case(PREFIX)
            && media_type[media_type.len() - SUFFIX.len()..].eq_ignore_ascii_case(SUFFIX))
}
