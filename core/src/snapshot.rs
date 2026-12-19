//! A Snapshot is everything Delta needs to know about a merge request: its metadata and the
//! old and new content of every changed file. Sources build one; everything else reads it.

use std::collections::BTreeMap;
use std::fs;

use serde::{Deserialize, Serialize};

use crate::{Result, delta_dir, github, gitlab, local};

/// Where a snapshot came from, so more files can be fetched later (for `read_file` and `@code`).
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Origin {
    Local { repo_path: String },
    Github { host: String, repo: String, number: u64 },
    Gitlab { host: String, project: String, iid: u64 },
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Snapshot {
    pub id: String,
    pub origin: Origin,
    pub url: Option<String>,
    /// Display name, e.g. "spring-projects/spring-framework".
    pub repo: String,
    pub title: String,
    pub description: String,
    pub source_branch: String,
    pub target_branch: String,
    /// The merge base: what the MR is compared against.
    pub base: String,
    pub head: String,
    pub files: Vec<FileChange>,
    /// Unchanged files read at `head` for context, by path.
    #[serde(default)]
    pub extra_files: BTreeMap<String, String>,
    /// Things the agent should know, e.g. uncommitted local changes.
    #[serde(default)]
    pub warnings: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct FileChange {
    pub path: String,
    /// Only for renamed files.
    pub old_path: Option<String>,
    pub status: Status,
    /// Content at `base`; empty if the file was added or is binary.
    pub old: String,
    /// Content at `head`; empty if the file was deleted or is binary.
    pub new: String,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Added,
    Modified,
    Deleted,
    Renamed,
    Binary,
}

impl Snapshot {
    pub fn new_id() -> String {
        uuid::Uuid::new_v4().simple().to_string()
    }

    pub fn save(&self) -> Result<()> {
        let dir = delta_dir().join("snapshots");
        fs::create_dir_all(&dir).map_err(|e| format!("Can't create {}: {e}", dir.display()))?;
        let json = serde_json::to_string(self).map_err(|e| e.to_string())?;
        fs::write(dir.join(format!("{}.json", self.id)), json).map_err(|e| e.to_string())
    }

    pub fn load(id: &str) -> Result<Snapshot> {
        let path = delta_dir().join("snapshots").join(format!("{id}.json"));
        let json = fs::read_to_string(&path)
            .map_err(|_| format!("Unknown diff_id \"{id}\". Call get_mr_diff first."))?;
        serde_json::from_str(&json).map_err(|e| format!("Snapshot {id} is corrupt: {e}"))
    }

    /// Whether the MR's commits have changed since this snapshot was taken.
    pub fn is_outdated(&self) -> Result<bool> {
        let head = match &self.origin {
            Origin::Local { repo_path } => local::head(repo_path, &self.source_branch)?,
            Origin::Github { host, repo, number } => github::head(host, repo, *number)?,
            Origin::Gitlab { host, project, iid } => gitlab::head(host, project, *iid)?,
        };
        Ok(head != self.head)
    }

    pub fn file(&self, path: &str) -> Option<&FileChange> {
        self.files.iter().find(|file| file.path == path)
    }

    /// A file's content at `head`, if Delta already has it.
    pub fn text_at_head(&self, path: &str) -> Option<&str> {
        match self.file(path) {
            Some(file) if file.status == Status::Deleted => None,
            Some(file) => Some(&file.new),
            None => self.extra_files.get(path).map(String::as_str),
        }
    }

    /// A file's content at `head`, fetched from the source and kept if Delta doesn't have it yet.
    pub fn fetch_at_head(&mut self, path: &str) -> Result<&str> {
        if self.text_at_head(path).is_none() && self.file(path).is_none() {
            let bytes = fetch_file(&self.origin, &self.head, path)?
                .ok_or_else(|| format!("\"{path}\" doesn't exist at head"))?;
            let text = as_text(bytes).ok_or_else(|| format!("\"{path}\" is a binary file"))?;
            self.extra_files.insert(path.to_string(), text);
        }
        self.text_at_head(path)
            .ok_or_else(|| format!("\"{path}\" was deleted by this MR"))
    }
}

/// A file's bytes at a commit, or None if it doesn't exist there.
pub fn fetch_file(origin: &Origin, sha: &str, path: &str) -> Result<Option<Vec<u8>>> {
    match origin {
        Origin::Local { repo_path } => local::file_at(repo_path, sha, path),
        Origin::Github { host, repo, .. } => github::file_at(host, repo, sha, path),
        Origin::Gitlab { host, project, .. } => gitlab::file_at(host, project, sha, path),
    }
}

/// File bytes as text, or None if the file is binary.
pub fn as_text(bytes: Vec<u8>) -> Option<String> {
    if bytes.contains(&0) {
        return None;
    }
    String::from_utf8(bytes).ok()
}

/// Build a FileChange from the content at both sides, marking binary files.
pub fn file_change(
    path: String,
    old_path: Option<String>,
    status: Status,
    old: Option<Vec<u8>>,
    new: Option<Vec<u8>>,
) -> FileChange {
    let old = old.map(as_text);
    let new = new.map(as_text);
    let is_binary = matches!(old, Some(None)) || matches!(new, Some(None));
    FileChange {
        path,
        old_path,
        status: if is_binary { Status::Binary } else { status },
        old: old.flatten().unwrap_or_default(),
        new: new.flatten().unwrap_or_default(),
    }
}
