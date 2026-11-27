use axum::http::{HeaderMap, HeaderValue, header};

use super::LanguageOptions;

pub(super) fn read(options: &LanguageOptions, headers: &HeaderMap) -> Option<String> {
    let explicit = headers
        .get(&options.request_header)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| select(options, value.trim()));
    explicit
        .or_else(|| browser(options, headers))
        .or_else(|| options.fallback.as_deref().and_then(|tag| select(options, tag)))
        .map(str::to_owned)
}

fn browser<'a>(options: &'a LanguageOptions, headers: &'a HeaderMap) -> Option<&'a str> {
    let mut best = None;
    let mut best_quality = 0.0;
    for value in headers.get_all(header::ACCEPT_LANGUAGE).iter().take(8) {
        let Ok(value) = value.to_str() else { continue };
        if value.len() > 4096 {
            continue;
        }
        for item in value.split(',') {
            let (tag, quality) = item.split_once(';').map_or((item, Some(1.0)), |(tag, param)| {
                let quality = param.trim().strip_prefix("q=").and_then(quality);
                (tag, quality)
            });
            if let Some(quality) = quality
                && quality > best_quality
                && let Some(language) = select(options, tag.trim())
            {
                best = Some(language);
                best_quality = quality;
            }
        }
    }
    best
}

fn quality(value: &str) -> Option<f32> {
    let (whole, fraction) = value.split_once('.').unwrap_or((value, ""));
    if !matches!(whole, "0" | "1")
        || fraction.len() > 3
        || !fraction.bytes().all(|byte| byte.is_ascii_digit())
    {
        return None;
    }
    value.parse::<f32>().ok().filter(|value| (0.0..=1.0).contains(value))
}

fn select<'a>(options: &'a LanguageOptions, tag: &'a str) -> Option<&'a str> {
    if tag.is_empty()
        || tag.len() > 63
        || !tag.split('-').all(|part| {
            (1..=8).contains(&part.len()) && part.bytes().all(|byte| byte.is_ascii_alphanumeric())
        })
    {
        return None;
    }
    let mut parts = tag.split('-');
    let first = parts.next()?;
    if !first.bytes().all(|byte| byte.is_ascii_alphabetic()) {
        return None;
    }
    if options.supported.is_empty() {
        return Some(tag);
    }
    options
        .supported
        .iter()
        .find(|value| value.eq_ignore_ascii_case(tag))
        .or_else(|| options.supported.iter().find(|value| value.eq_ignore_ascii_case(first)))
        .map(String::as_str)
}

pub(super) fn write_headers(
    options: &LanguageOptions, language: Option<&str>, headers: &mut HeaderMap,
) {
    headers.append(header::VARY, HeaderValue::from_static("accept-language"));
    if options.request_header != header::ACCEPT_LANGUAGE
        && let Ok(value) = HeaderValue::from_str(options.request_header.as_str())
    {
        headers.append(header::VARY, value);
    }
    if let Some((name, language)) = options.response_header.as_ref().zip(language)
        && let Ok(value) = HeaderValue::from_str(language)
    {
        super::super::write_metadata_header(headers, name, value);
    }
}
