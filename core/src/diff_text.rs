//! The plain text the coding agent reads: the style guide, the MR's details, and a diff with a
//! line number on every row, so the agent never has to count lines itself.

use crate::diff::{Kind, Row, rows};
use crate::snapshot::{FileChange, Snapshot, Status};

const STYLE_GUIDE: &str = include_str!("../../REVIEW_STYLE_GUIDE.md");
/// Lines of unchanged code shown around each change.
const CONTEXT_LINES: usize = 3;
/// shortcut: past this many characters the agent gets a file list and pages through it; tune if agents struggle.
const MAX_CHARS: usize = 80_000;

const NUMBERING: &str = "Line numbers are the NEW file's. A removed line (-) carries the number of the line \
that now sits in its place. Use these numbers for segment `lines` and @code tags. \
Use read_file to see more of any file.\n\n";

/// The whole MR, or only `only_files` when the agent pages through a big one.
pub fn mr_text(snapshot: &Snapshot, only_files: &[String]) -> String {
    let files: Vec<&FileChange> = snapshot
        .files
        .iter()
        .filter(|file| only_files.is_empty() || only_files.contains(&file.path))
        .collect();
    let diffs: Vec<String> = files.iter().map(|file| file_diff(file)).collect();

    let mut text = String::new();
    if only_files.is_empty() {
        text += STYLE_GUIDE;
        text += "\n\n";
    }
    text += &header(snapshot);

    if only_files.is_empty() && diffs.iter().map(String::len).sum::<usize>() > MAX_CHARS {
        text += &format!(
            "This MR is too big to show at once. Call get_mr_diff again with diff_id = \"{}\" and \
             `files` set to a few of these paths at a time:\n\n",
            snapshot.id
        );
        for file in &files {
            text += &format!("- {}\n", file_title(file, &rows(file)));
        }
    } else {
        text += NUMBERING;
        text += &diffs.concat();
    }
    text
}

/// A file at head with line numbers, for read_file.
pub fn file_text(path: &str, content: &str, start: Option<usize>, end: Option<usize>) -> String {
    let start = start.unwrap_or(1).max(1);
    let end = end.unwrap_or(usize::MAX);
    let mut text = format!("## {path} (at the MR's head)\n");
    for (index, line) in content.lines().enumerate().map(|(index, line)| (index + 1, line)) {
        if (start..=end).contains(&index) {
            text += &format!("{index:>6}  {line}\n");
        }
    }
    text
}

fn header(snapshot: &Snapshot) -> String {
    let (added, removed) = snapshot.files.iter().flat_map(rows).fold((0, 0), |(a, r), row| match row.kind {
        Kind::Added => (a + 1, r),
        Kind::Removed => (a, r + 1),
        Kind::Same => (a, r),
    });
    let mut text = format!("# Merge request (diff_id: {})\n", snapshot.id);
    if let Some(url) = &snapshot.url {
        text += &format!("link:     {url}\n");
    }
    text += &format!("title:    {}\n", snapshot.title);
    text += &format!("repo:     {}\n", snapshot.repo);
    text += &format!(
        "branches: {} → {} (head {}, merge base {})\n",
        snapshot.source_branch,
        snapshot.target_branch,
        short(&snapshot.head),
        short(&snapshot.base)
    );
    text += &format!("changed:  {} files, +{added} −{removed}\n", snapshot.files.len());
    for warning in &snapshot.warnings {
        text += &format!("warning:  {warning}\n");
    }
    if !snapshot.description.trim().is_empty() {
        text += &format!("\n## Description\n{}\n", snapshot.description.trim());
    }
    text + "\n"
}

fn file_diff(file: &FileChange) -> String {
    let rows = rows(file);
    let mut text = format!("## {}\n", file_title(file, &rows));
    if file.status == Status::Binary {
        return text + "(binary file, not shown)\n\n";
    }

    // Show each changed row plus CONTEXT_LINES rows around it.
    let changed: Vec<usize> = (0..rows.len()).filter(|&i| rows[i].kind != Kind::Same).collect();
    let shown = |i: usize| changed.iter().any(|&c| c.abs_diff(i) <= CONTEXT_LINES);
    let mut last_shown = None;
    for (index, row) in rows.iter().enumerate().filter(|(index, _)| shown(*index)) {
        if last_shown.is_some_and(|last| index > last + 1) {
            text += "         ⋮\n";
        }
        text += &format_row(row);
        last_shown = Some(index);
    }
    text + "\n"
}

fn file_title(file: &FileChange, rows: &[Row]) -> String {
    let added = rows.iter().filter(|row| row.kind == Kind::Added).count();
    let removed = rows.iter().filter(|row| row.kind == Kind::Removed).count();
    match (file.status, &file.old_path) {
        (Status::Binary, _) => format!("{} (binary)", file.path),
        (Status::Renamed, Some(old_path)) => {
            format!("{} (renamed from {old_path}, +{added} −{removed})", file.path)
        }
        (status, _) => format!("{} ({}, +{added} −{removed})", file.path, format!("{status:?}").to_lowercase()),
    }
}

fn format_row(row: &Row) -> String {
    let marker = match row.kind {
        Kind::Same => ' ',
        Kind::Added => '+',
        Kind::Removed => '-',
    };
    format!("{marker} {:>5}  {}\n", row.line, row.text)
}

fn short(sha: &str) -> &str {
    &sha[..sha.len().min(7)]
}
