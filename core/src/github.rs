//! Snapshot of a GitHub pull request (github.com or GitHub Enterprise), through the REST API.

use serde_json::Value;

use crate::http::{encode_path, get, get_json, text};
use crate::snapshot::{Origin, Snapshot, Status, file_change};
use crate::{Result, config};

pub fn snapshot(host: &str, repo: &str, number: u64, url: &str) -> Result<Snapshot> {
    let pr = pull_request(host, repo, number)?;
    let head = text(&pr, "/head/sha");

    // "base...head" compares against the merge base, like GitHub's own diff view.
    let compare_path = format!("/repos/{repo}/compare/{}...{head}", text(&pr, "/base/sha"));
    let compare = get_json(host, &api(host, &compare_path), &headers(host, false))?;
    let base = text(&compare, "/merge_base_commit/sha");

    // shortcut: compare lists at most 300 files; page through /pulls/{n}/files for bigger PRs.
    let mut files = vec![];
    for file in compare["files"].as_array().into_iter().flatten() {
        let path = text(file, "/filename");
        let (status, old_path) = match file["status"].as_str() {
            Some("added") => (Status::Added, None),
            Some("removed") => (Status::Deleted, None),
            Some("renamed") => (Status::Renamed, Some(text(file, "/previous_filename"))),
            _ => (Status::Modified, None),
        };
        let old = match status {
            Status::Added => None,
            _ => file_at(host, repo, &base, old_path.as_deref().unwrap_or(&path))?,
        };
        let new = match status {
            Status::Deleted => None,
            _ => file_at(host, repo, &head, &path)?,
        };
        files.push(file_change(path, old_path, status, old, new));
    }

    Ok(Snapshot {
        id: Snapshot::new_id(),
        origin: Origin::Github { host: host.into(), repo: repo.into(), number },
        url: Some(url.into()),
        repo: repo.into(),
        title: text(&pr, "/title"),
        description: pr["body"].as_str().unwrap_or_default().to_string(),
        source_branch: text(&pr, "/head/label"), // "owner:branch", so forks are clear
        target_branch: text(&pr, "/base/ref"),
        base,
        head,
        files,
        extra_files: Default::default(),
        warnings: vec![],
    })
}

/// The pull request's newest commit right now.
pub fn head(host: &str, repo: &str, number: u64) -> Result<String> {
    Ok(text(&pull_request(host, repo, number)?, "/head/sha"))
}

fn pull_request(host: &str, repo: &str, number: u64) -> Result<Value> {
    get_json(host, &api(host, &format!("/repos/{repo}/pulls/{number}")), &headers(host, false))
}

/// A file's bytes at a commit, or None if it doesn't exist there.
pub fn file_at(host: &str, repo: &str, sha: &str, path: &str) -> Result<Option<Vec<u8>>> {
    // Without a token the API allows only 60 requests an hour, and a review needs two per file.
    // Public files on github.com come from raw.githubusercontent.com instead, which doesn't count.
    if host == "github.com" && config::token(host).is_none() {
        let url = format!("https://raw.githubusercontent.com/{repo}/{sha}/{}", encode_path(path));
        return get(host, &url, &[]);
    }
    let url = api(host, &format!("/repos/{repo}/contents/{}?ref={sha}", encode_path(path)));
    get(host, &url, &headers(host, true))
}

fn api(host: &str, path: &str) -> String {
    match host {
        "github.com" => format!("https://api.github.com{path}"),
        _ => format!("https://{host}/api/v3{path}"), // GitHub Enterprise
    }
}

fn headers(host: &str, raw: bool) -> Vec<(&'static str, String)> {
    let accept = if raw { "application/vnd.github.raw+json" } else { "application/vnd.github+json" };
    let mut headers = vec![("Accept", accept.to_string()), ("X-GitHub-Api-Version", "2022-11-28".into())];
    // No token is fine for public repos on github.com, within GitHub's low anonymous rate limit.
    if let Some(token) = config::token(host) {
        headers.push(("Authorization", format!("Bearer {token}")));
    }
    headers
}
