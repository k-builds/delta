//! Turn a saved review into what the app draws: markdown and code blocks per segment part,
//! plus each segment file's full rows for the full-file panel. All from the review file alone.

use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use serde::Serialize;

use crate::diff::{Kind, Row, numbered, rows};
use crate::review::{Example, Finding, Review, Segment, code_tags};
use crate::snapshot::Snapshot;

#[derive(Serialize, Debug, PartialEq)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Block {
    Markdown { text: String },
    /// `diff` is false when the range has no changes: the app shows it as plain code.
    Code { file: String, diff: bool, rows: Vec<Row> },
}

#[derive(Serialize)]
pub struct RenderedSegment {
    pub title: String,
    pub summary: Option<String>,
    pub file: String,
    pub lines: [usize; 2],
    pub context: Vec<Block>,
    pub change: Vec<Block>,
    pub review: Vec<Block>,
    /// The segment's changes that none of its parts show, so the app can say what was left out.
    pub hidden: Vec<Block>,
    pub example: Option<Example>,
    pub findings: Option<Vec<Finding>>,
}

#[derive(Serialize)]
pub struct RenderedReview {
    pub id: String,
    pub title: String,
    pub url: Option<String>,
    pub repo: String,
    pub source_branch: String,
    pub target_branch: String,
    pub created_at: DateTime<Utc>,
    /// Markdown; None in reviews saved before overviews existed.
    pub overview: Option<String>,
    pub example: Option<Example>,
    pub segments: Vec<RenderedSegment>,
    /// Full rows of every segment's file, for the full-file panel.
    pub files: BTreeMap<String, Vec<Row>>,
}

pub fn render(review: &Review) -> RenderedReview {
    let snapshot = &review.snapshot;
    let segments = review
        .segments
        .iter()
        .map(|segment| RenderedSegment {
            title: segment.title.clone(),
            summary: segment.summary.clone(),
            file: segment.file.clone(),
            lines: segment.lines,
            context: blocks(snapshot, &segment.context, &segment.file),
            change: blocks(snapshot, &segment.change, &segment.file),
            review: blocks(snapshot, &segment.review, &segment.file),
            hidden: hidden(snapshot, segment),
            example: segment.example.clone(),
            findings: segment.findings.clone(),
        })
        .collect();
    let files = review
        .segments
        .iter()
        .filter_map(|segment| snapshot.file(&segment.file))
        .map(|file| (file.path.clone(), rows(file)))
        .collect();

    RenderedReview {
        id: review.id.clone(),
        title: review.title.clone(),
        url: snapshot.url.clone(),
        repo: snapshot.repo.clone(),
        source_branch: snapshot.source_branch.clone(),
        target_branch: snapshot.target_branch.clone(),
        created_at: review.created_at,
        overview: review.overview.clone(),
        example: review.example.clone(),
        segments,
        files,
    }
}

/// Split markdown at its @code tags: text, code, text, …
fn blocks(snapshot: &Snapshot, markdown: &str, segment_file: &str) -> Vec<Block> {
    let mut blocks = vec![];
    let mut position = 0;
    for tag in code_tags(markdown) {
        push_markdown(&mut blocks, &markdown[position..tag.range.start]);
        blocks.push(snippet(snapshot, tag.file.unwrap_or(segment_file), tag.start, tag.end));
        position = tag.range.end;
    }
    push_markdown(&mut blocks, &markdown[position..]);
    blocks
}

fn push_markdown(blocks: &mut Vec<Block>, text: &str) {
    if !text.trim().is_empty() {
        blocks.push(Block::Markdown { text: text.trim().to_string() });
    }
}

/// Snippets of the segment's changed lines that no @code tag in the segment shows.
fn hidden(snapshot: &Snapshot, segment: &Segment) -> Vec<Block> {
    // Changes this close together share a snippet, with the unchanged lines between them.
    const MAX_GAP: usize = 6;

    let Some(file) = snapshot.file(&segment.file) else { return vec![] };
    let shown: Vec<_> = [&segment.context, &segment.change, &segment.review]
        .into_iter()
        .flat_map(|markdown| code_tags(markdown))
        .filter(|tag| tag.file.is_none_or(|path| path == segment.file))
        .map(|tag| tag.start..=tag.end)
        .collect();

    let mut ranges: Vec<(usize, usize)> = vec![];
    let mut passed_shown_line = false;
    for row in rows(file).iter().filter(|row| (segment.lines[0]..=segment.lines[1]).contains(&row.line)) {
        if shown.iter().any(|range| range.contains(&row.line)) {
            passed_shown_line = true;
        } else if row.kind != Kind::Same && !row.text.trim().is_empty() {
            match ranges.last_mut() {
                Some((_, end)) if !passed_shown_line && row.line <= *end + MAX_GAP => *end = row.line,
                _ => ranges.push((row.line, row.line)),
            }
            passed_shown_line = false;
        }
    }
    ranges.into_iter().map(|(start, end)| snippet(snapshot, &segment.file, start, end)).collect()
}

fn snippet(snapshot: &Snapshot, file: &str, start: usize, end: usize) -> Block {
    let all_rows = match snapshot.file(file) {
        Some(change) => rows(change),
        None => numbered(snapshot.extra_files.get(file).map_or("", String::as_str), Kind::Same),
    };
    let picked: Vec<Row> = all_rows.into_iter().filter(|row| (start..=end).contains(&row.line)).collect();
    Block::Code {
        file: file.to_string(),
        diff: picked.iter().any(|row| row.kind != Kind::Same),
        rows: dedent(picked),
    }
}

/// Remove the indentation the snippet's lines share, so deep code doesn't start mid-screen.
fn dedent(mut rows: Vec<Row>) -> Vec<Row> {
    for row in &mut rows {
        row.text = row.text.replace('\t', "    ");
    }
    let indent = rows
        .iter()
        .filter(|row| !row.text.trim().is_empty())
        .map(|row| row.text.len() - row.text.trim_start().len())
        .min()
        .unwrap_or(0);
    for row in &mut rows {
        row.text = row.text.get(indent..).unwrap_or("").to_string();
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(text: &str) -> Row {
        Row { kind: Kind::Same, line: 1, text: text.to_string() }
    }

    #[test]
    fn dedent_removes_shared_indentation_and_expands_tabs() {
        let rows = dedent(vec![row("\t\tif (x) {"), row(""), row("\t\t\treturn;")]);
        let texts: Vec<&str> = rows.iter().map(|row| row.text.as_str()).collect();
        assert_eq!(texts, vec!["if (x) {", "", "    return;"]);
    }
}
