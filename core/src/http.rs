//! The one place Delta makes HTTP requests (to GitHub and GitLab APIs).

use std::sync::LazyLock;

use reqwest::StatusCode;
use reqwest::blocking::Client;
use serde_json::Value;

use crate::{Result, config};

static CLIENT: LazyLock<Client> = LazyLock::new(|| {
    Client::builder().user_agent("delta").build().expect("HTTP client")
});

/// GET a URL on `host`. Returns None on 404, so callers can tell "missing" from "failed".
pub fn get(host: &str, url: &str, headers: &[(&str, String)]) -> Result<Option<Vec<u8>>> {
    let mut request = CLIENT.get(url);
    for (name, value) in headers {
        request = request.header(*name, value);
    }
    let response = request.send().map_err(|e| format!("Can't reach {host}: {e}"))?;
    match response.status() {
        StatusCode::NOT_FOUND => Ok(None),
        StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => Err(format!(
            "{host} refused the request ({}). {}",
            response.status(),
            config::token_hint(host)
        )),
        status if !status.is_success() => Err(format!("{host} answered {status} for {url}")),
        _ => Ok(Some(response.bytes().map_err(|e| e.to_string())?.to_vec())),
    }
}

/// GET a JSON document that must exist (a 404 means the MR is missing or the token can't see it).
pub fn get_json(host: &str, url: &str, headers: &[(&str, String)]) -> Result<Value> {
    let bytes = get(host, url, headers)?
        .ok_or_else(|| format!("Not found: {url}. {}", config::token_hint(host)))?;
    serde_json::from_slice(&bytes).map_err(|e| format!("{host} sent invalid JSON: {e}"))
}

/// The string at a JSON pointer like "/head/sha", or "" if it's missing.
pub fn text(value: &Value, pointer: &str) -> String {
    value.pointer(pointer).and_then(Value::as_str).unwrap_or_default().to_string()
}

/// Percent-encode each part of a file path, keeping the slashes.
pub fn encode_path(path: &str) -> String {
    path.split('/').map(|part| urlencoding::encode(part).into_owned()).collect::<Vec<_>>().join("/")
}
