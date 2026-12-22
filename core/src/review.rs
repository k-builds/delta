//! A review: the agent's segments plus the snapshot they describe, saved as one self-contained
//! file in ~/.delta/reviews. It renders without git, the network, or the repo.

use std::fs;
use std::ops::Range;
use std::sync::LazyLock;

use chrono::{DateTime, Utc};
use regex::Regex;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::snapshot::{Origin, Snapshot};
use crate::{Result, delta_dir, validate};

/// One step of the review, in reading order.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug)]
pub struct Segment {
    /// Short name for this step, e.g. "New helper: handleAsyncError()".
    pub title: String,
    /// One plain sentence: what this step does, shown in the overview's list of steps.
    // None only in reviews saved before overviews existed.
    #[schemars(required)]
    pub summary: Option<String>,
    /// Path of a changed file, exactly as shown by get_mr_diff.
    pub file: String,
    /// Inclusive line range [start, end] in that file, numbered as in get_mr_diff.
    pub lines: [usize; 2],
    /// Markdown. Where this code lives and what the reader needs to know to follow it.
    pub context: String,
    /// Markdown. What changed (before vs. after) and why.
    pub change: String,
    /// Markdown. Is the change correct? Findings labelled Bug / Risk / Question / Nit, or "Looks right."
    pub review: String,
    /// The behaviour this segment's own code changes, as one concrete case, or null when it changes
    /// nothing a caller or user can observe on its own (new code nothing uses yet, a refactor, a test).
    // None also in reviews saved before examples existed.
    #[schemars(required)]
    pub example: Option<Example>,
    /// Every finding in `review`, worst first, or [] when it looks right.
    // None only in reviews saved before findings existed.
    #[schemars(required)]
    pub findings: Option<Vec<Finding>>,
}

/// Short markdown, one line each. Inline `code` is fine; no @code tags.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
pub struct Example {
    /// The situation, read after "When", e.g. "a client sends a YAML request body".
    pub case: String,
    /// What happened before this MR, e.g. "Rejected with 415 Unsupported Media Type".
    pub before: String,
    /// What happens now, e.g. "Read into a `Flux` of objects".
    pub after: String,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
pub struct Finding {
    pub kind: FindingKind,
    /// One short plain-text sentence that makes sense without reading the segment.
    pub summary: String,
    /// True when the problem was already there before this MR, so the MR didn't cause it.
    #[serde(default)]
    pub existed_before: bool,
}

/// The same labels the review text uses.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum FindingKind {
    Bug,
    Risk,
    Question,
    Nit,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Review {
    pub version: u32,
    /// One review per MR: submitting again replaces it.
    pub id: String,
    pub created_at: DateTime<Utc>,
    pub title: String,
    /// Markdown shown before the first segment. None in reviews saved before overviews existed.
    #[serde(default)]
    pub overview: Option<String>,
    /// The MR's overall behaviour change, shown with the overview. None when there isn't one.
    #[serde(default)]
    pub example: Option<Example>,
    pub snapshot: Snapshot,
    pub segments: Vec<Segment>,
}

/// What the app's sidebar needs.
#[derive(Serialize)]
pub struct Summary {
    pub id: String,
    pub title: String,
    pub repo: String,
    pub source_branch: String,
    pub target_branch: String,
    pub url: Option<String>,
    pub created_at: DateTime<Utc>,
}

/// Check the segments against the MR and, if they pass, save the review.
/// On failure, returns every problem at once so the agent can fix them in one pass.
pub fn submit(
    diff_id: &str,
    title: &str,
    overview: &str,
    example: Option<Example>,
    segments: Vec<Segment>,
) -> std::result::Result<Review, Vec<String>> {
    let mut snapshot = Snapshot::load(diff_id).map_err(|e| vec![e])?;

    // Fetch unchanged files that @code tags point at, so the review can show them offline.
    // A file that can't be fetched is reported by validate::check.
    for segment in &segments {
        for text in [&segment.context, &segment.change, &segment.review] {
            for file in code_tags(text).into_iter().filter_map(|tag| tag.file) {
                let _ = snapshot.fetch_at_head(file);
            }
        }
    }

    let mut problems = validate::check(&snapshot, &segments);
    if overview.trim().is_empty() {
        problems.insert(0, "\"overview\" is empty".to_string());
    }
    if let Some(example) = &example {
        validate::check_example(example, "example", &mut problems);
    }
    if !problems.is_empty() {
        return Err(problems);
    }
    let review = Review {
        version: 1,
        id: review_id(&snapshot),
        created_at: Utc::now(),
        title: title.to_string(),
        overview: Some(overview.to_string()),
        example,
        snapshot,
        segments,
    };
    review.save().map_err(|e| vec![e])?;
    Ok(review)
}

impl Review {
    pub fn save(&self) -> Result<()> {
        let dir = delta_dir().join("reviews");
        fs::create_dir_all(&dir).map_err(|e| format!("Can't create {}: {e}", dir.display()))?;
        let json = serde_json::to_string(self).map_err(|e| e.to_string())?;
        fs::write(dir.join(format!("{}.json", self.id)), json).map_err(|e| e.to_string())
    }

    pub fn load(id: &str) -> Result<Review> {
        let path = delta_dir().join("reviews").join(format!("{id}.json"));
        let json = fs::read_to_string(&path).map_err(|_| format!("No review \"{id}\""))?;
        serde_json::from_str(&json).map_err(|e| format!("Review {id} is corrupt: {e}"))
    }

    pub fn delete(id: &str) -> Result<()> {
        let path = delta_dir().join("reviews").join(format!("{id}.json"));
        fs::remove_file(&path).map_err(|e| format!("Can't delete {}: {e}", path.display()))
    }

    /// All saved reviews, newest first. Unreadable files are skipped.
    pub fn list() -> Vec<Summary> {
        let Ok(entries) = fs::read_dir(delta_dir().join("reviews")) else { return vec![] };
        // shortcut: parses every whole review (file contents included); keep an index if this gets slow.
        let mut summaries: Vec<Summary> = entries
            .filter_map(|entry| fs::read_to_string(entry.ok()?.path()).ok())
            .filter_map(|json| serde_json::from_str::<Review>(&json).ok())
            .map(|review| Summary {
                id: review.id,
                title: review.title,
                repo: review.snapshot.repo,
                source_branch: review.snapshot.source_branch,
                target_branch: review.snapshot.target_branch,
                url: review.snapshot.url,
                created_at: review.created_at,
            })
            .collect();
        summaries.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        summaries
    }
}

/// A stable, readable file name per MR, e.g. "github.com-spring-projects-spring-framework-37859".
fn review_id(snapshot: &Snapshot) -> String {
    let key = match &snapshot.origin {
        Origin::Github { host, repo, number } => format!("{host}-{repo}-{number}"),
        Origin::Gitlab { host, project, iid } => format!("{host}-{project}-{iid}"),
        Origin::Local { .. } => {
            format!("local-{}-{}-{}", snapshot.repo, snapshot.source_branch, snapshot.target_branch)
        }
    };
    key.chars().map(|c| if c.is_ascii_alphanumeric() || "-_.".contains(c) { c } else { '-' }).collect()
}

/// `@code 64-83` (lines of the segment's file) or `@code path/to/File.java 10-20`, alone on a line.
pub static CODE_TAG: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?m)^@code (?:(\S+) )?(\d+)-(\d+)[ \t]*$").unwrap());

pub struct CodeTag<'a> {
    /// None means the segment's own file.
    pub file: Option<&'a str>,
    pub start: usize,
    pub end: usize,
    /// Where the tag sits in the markdown.
    pub range: Range<usize>,
}

pub fn code_tags(markdown: &str) -> Vec<CodeTag<'_>> {
    CODE_TAG
        .captures_iter(markdown)
        .map(|tag| CodeTag {
            file: tag.get(1).map(|file| file.as_str()),
            start: tag[2].parse().unwrap_or(0),
            end: tag[3].parse().unwrap_or(0),
            range: tag.get(0).unwrap().range(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn code_tags_with_and_without_a_file() {
        let tags = code_tags("Intro\n\n@code 64-83\n\nMore\n@code src/Other.java 1-9\n@code bad\n");
        assert_eq!(tags.len(), 2);
        assert_eq!((tags[0].file, tags[0].start, tags[0].end), (None, 64, 83));
        assert_eq!((tags[1].file, tags[1].start, tags[1].end), (Some("src/Other.java"), 1, 9));
    }
}
