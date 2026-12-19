//! Snapshot of a local branch: what HEAD adds compared to a target branch. The only git code.

use std::path::Path;
use std::process::Command;

use crate::Result;
use crate::snapshot::{Origin, Snapshot, Status, file_change};

pub fn snapshot(repo_path: &str, target: &str) -> Result<Snapshot> {
    let root = git(repo_path, &["rev-parse", "--show-toplevel"])
        .map_err(|_| format!("\"{repo_path}\" is not a git repository"))?;
    let root = root.trim();
    git(root, &["rev-parse", "--verify", &format!("{target}^{{commit}}")])
        .map_err(|_| format!("\"{target}\" isn't a branch or commit in {root}"))?;

    let head = git(root, &["rev-parse", "HEAD"])?.trim().to_string();
    let base = git(root, &["merge-base", target, "HEAD"])?.trim().to_string();
    let mut source = git(root, &["rev-parse", "--abbrev-ref", "HEAD"])?.trim().to_string();
    if source == "HEAD" {
        source = head[..7].to_string(); // detached HEAD
    }

    let name_status = git(root, &["diff", "--name-status", "-z", "-M", &base, &head])?;
    let mut files = vec![];
    for (status, path, old_path) in parse_name_status(&name_status) {
        let old = match status {
            Status::Added => None,
            _ => file_at(root, &base, old_path.as_deref().unwrap_or(&path))?,
        };
        let new = match status {
            Status::Deleted => None,
            _ => file_at(root, &head, &path)?,
        };
        files.push(file_change(path, old_path, status, old, new));
    }
    if files.is_empty() {
        return Err(format!("HEAD has no changes compared to \"{target}\""));
    }

    let mut warnings = vec![];
    if !git(root, &["status", "--porcelain"])?.trim().is_empty() {
        warnings.push("There are uncommitted changes. They are not part of this review.".into());
    }

    let repo = Path::new(root).file_name().map_or(root.into(), |name| name.to_string_lossy().into());
    Ok(Snapshot {
        id: Snapshot::new_id(),
        origin: Origin::Local { repo_path: root.to_string() },
        url: None,
        repo,
        title: format!("{source} → {target}"),
        description: String::new(),
        source_branch: source,
        target_branch: target.to_string(),
        base,
        head,
        files,
        extra_files: Default::default(),
        warnings,
    })
}

/// The branch's newest commit right now, whichever branch is checked out.
pub fn head(repo_path: &str, branch: &str) -> Result<String> {
    Ok(git(repo_path, &["rev-parse", "--verify", &format!("{branch}^{{commit}}")])?.trim().to_string())
}

/// A file's bytes at a commit, or None if it doesn't exist there.
pub fn file_at(repo_path: &str, sha: &str, path: &str) -> Result<Option<Vec<u8>>> {
    let output = Command::new("git")
        .args(["-C", repo_path, "show", &format!("{sha}:{path}")])
        .output()
        .map_err(|e| format!("Can't run git: {e}"))?;
    Ok(output.status.success().then_some(output.stdout))
}

fn git(repo_path: &str, args: &[&str]) -> Result<String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(repo_path)
        .args(args)
        .output()
        .map_err(|e| format!("Can't run git: {e}"))?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_string());
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// Parse `git diff --name-status -z -M` into (status, path, old path for renames).
fn parse_name_status(output: &str) -> Vec<(Status, String, Option<String>)> {
    let mut fields = output.split('\0').filter(|field| !field.is_empty());
    let mut changes = vec![];
    while let Some(code) = fields.next() {
        let first_path = fields.next().unwrap_or_default().to_string();
        let change = match code.chars().next() {
            Some('R') => {
                let new_path = fields.next().unwrap_or_default().to_string();
                (Status::Renamed, new_path, Some(first_path))
            }
            Some('C') => (Status::Added, fields.next().unwrap_or_default().to_string(), None),
            Some('A') => (Status::Added, first_path, None),
            Some('D') => (Status::Deleted, first_path, None),
            _ => (Status::Modified, first_path, None),
        };
        changes.push(change);
    }
    changes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn name_status_with_renames() {
        let output = "M\0src/a.rs\0R087\0old/b.rs\0new/b.rs\0A\0c.rs\0D\0d.rs\0";
        assert_eq!(
            parse_name_status(output),
            vec![
                (Status::Modified, "src/a.rs".into(), None),
                (Status::Renamed, "new/b.rs".into(), Some("old/b.rs".into())),
                (Status::Added, "c.rs".into(), None),
                (Status::Deleted, "d.rs".into(), None),
            ]
        );
    }
}
