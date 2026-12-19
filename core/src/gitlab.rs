//! Snapshot of a GitLab merge request (gitlab.com or self-hosted), through the REST API.

use crate::http::{get, get_json, text};
use crate::snapshot::{Origin, Snapshot, Status, file_change};
use crate::{Result, config};

pub fn snapshot(host: &str, project: &str, iid: u64, url: &str) -> Result<Snapshot> {
    let mr_path = mr_path(project, iid);
    let mr = get_json(host, &api(host, &mr_path), &headers(host))?;
    let base = text(&mr, "/diff_refs/base_sha"); // the merge base
    let head = text(&mr, "/diff_refs/head_sha");

    let mut files = vec![];
    for page in 1.. {
        let diffs_path = format!("{mr_path}/diffs?per_page=100&page={page}");
        let diffs = get_json(host, &api(host, &diffs_path), &headers(host))?;
        let diffs = diffs.as_array().cloned().unwrap_or_default();
        for diff in &diffs {
            let path = text(diff, "/new_path");
            let (status, old_path) = if diff["new_file"] == true {
                (Status::Added, None)
            } else if diff["deleted_file"] == true {
                (Status::Deleted, None)
            } else if diff["renamed_file"] == true {
                (Status::Renamed, Some(text(diff, "/old_path")))
            } else {
                (Status::Modified, None)
            };
            let old = match status {
                Status::Added => None,
                _ => file_at(host, project, &base, &text(diff, "/old_path"))?,
            };
            let new = match status {
                Status::Deleted => None,
                _ => file_at(host, project, &head, &path)?,
            };
            files.push(file_change(path, old_path, status, old, new));
        }
        if diffs.len() < 100 {
            break;
        }
    }

    Ok(Snapshot {
        id: Snapshot::new_id(),
        origin: Origin::Gitlab { host: host.into(), project: project.into(), iid },
        url: Some(url.into()),
        repo: project.into(),
        title: text(&mr, "/title"),
        description: text(&mr, "/description"),
        source_branch: text(&mr, "/source_branch"),
        target_branch: text(&mr, "/target_branch"),
        base,
        head,
        files,
        extra_files: Default::default(),
        warnings: vec![],
    })
}

/// The merge request's newest commit right now.
pub fn head(host: &str, project: &str, iid: u64) -> Result<String> {
    let mr = get_json(host, &api(host, &mr_path(project, iid)), &headers(host))?;
    Ok(text(&mr, "/diff_refs/head_sha"))
}

fn mr_path(project: &str, iid: u64) -> String {
    format!("/projects/{}/merge_requests/{iid}", urlencoding::encode(project))
}

/// A file's bytes at a commit, or None if it doesn't exist there.
pub fn file_at(host: &str, project: &str, sha: &str, path: &str) -> Result<Option<Vec<u8>>> {
    let file_path = format!(
        "/projects/{}/repository/files/{}/raw?ref={sha}",
        urlencoding::encode(project),
        urlencoding::encode(path) // GitLab wants the slashes encoded too
    );
    get(host, &api(host, &file_path), &headers(host))
}

fn api(host: &str, path: &str) -> String {
    format!("https://{host}/api/v4{path}")
}

fn headers(host: &str) -> Vec<(&'static str, String)> {
    match config::token(host) {
        Some(token) => vec![("PRIVATE-TOKEN", token)],
        None => vec![],
    }
}
