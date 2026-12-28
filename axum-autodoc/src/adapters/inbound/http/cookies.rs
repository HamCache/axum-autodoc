use axum::http::HeaderMap;
use axum::http::header::COOKIE;

#[cfg(any(feature = "garde", feature = "validator"))]
pub(super) fn cookie_pairs(headers: &HeaderMap) -> impl Iterator<Item = (&str, &str)> {
    headers
        .get_all(COOKIE)
        .into_iter()
        .filter_map(|header| std::str::from_utf8(header.as_bytes()).ok())
        .flat_map(|header| header.split(';'))
        .filter_map(|pair| pair.split_once('='))
        .map(|(name, value)| (name.trim(), unquoted(value.trim())))
}

#[cfg(any(feature = "garde", feature = "validator"))]
fn unquoted(value: &str) -> &str {
    value
        .strip_prefix('"')
        .and_then(|rest| rest.strip_suffix('"'))
        .unwrap_or(value)
}

pub(super) fn cookie_value<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a [u8]> {
    headers
        .get_all(COOKIE)
        .into_iter()
        .flat_map(|header| header.as_bytes().split(|byte| *byte == b';'))
        .find_map(|pair| {
            let end = pair.iter().position(|byte| *byte == b'=')?;
            let (found, value) = (pair.get(..end)?, pair.get(end + 1..)?);
            (found.trim_ascii() == name.as_bytes()).then(|| value.trim_ascii())
        })
        .map(|value| {
            value
                .strip_prefix(b"\"")
                .and_then(|rest| rest.strip_suffix(b"\""))
                .unwrap_or(value)
        })
}
