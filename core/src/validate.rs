//! Check a review's segments against the MR. Every problem is a sentence the agent can act on.

use crate::diff::{Kind, line_count, rows};
use crate::review::{CODE_TAG, Example, FindingKind, Segment, code_tags};
use crate::snapshot::{Snapshot, Status};

pub fn check(snapshot: &Snapshot, segments: &[Segment]) -> Vec<String> {
    let mut problems = vec![];
    if segments.is_empty() {
        problems.push("A review needs at least one segment.".to_string());
    }
    for (index, segment) in segments.iter().enumerate() {
        check_segment(snapshot, segment, &format!("segment {}", index + 1), &mut problems);
    }
    check_coverage(snapshot, segments, &mut problems);
    problems
}

fn check_segment(snapshot: &Snapshot, segment: &Segment, name: &str, problems: &mut Vec<String>) {
    match snapshot.file(&segment.file) {
        None => {
            let changed: Vec<&str> = snapshot.files.iter().map(|file| file.path.as_str()).collect();
            problems.push(format!(
                "{name}: \"{}\" is not changed by this MR. Changed files: {}",
                segment.file,
                changed.join(", ")
            ));
        }
        Some(file) if file.status == Status::Binary => problems.push(format!(
            "{name}: \"{}\" is binary. Mention it in another segment's text instead.",
            segment.file
        )),
        Some(file) => {
            let what = format!("{name}: lines {:?}", segment.lines);
            check_range(&what, segment.lines[0], segment.lines[1], &segment.file, line_count(&rows(file)), problems);
        }
    }

    for (part, text) in [("context", &segment.context), ("change", &segment.change), ("review", &segment.review)] {
        if text.trim().is_empty() {
            problems.push(format!("{name}: \"{part}\" is empty"));
        }
        for line in text.lines().filter(|line| line.starts_with("@code") && !CODE_TAG.is_match(line)) {
            problems.push(format!(
                "{name}, {part}: \"{line}\" should look like \"@code 10-20\" or \"@code path/to/File 10-20\", alone on its line"
            ));
        }
        for tag in code_tags(text) {
            let file = tag.file.unwrap_or(&segment.file);
            let what = format!("{name}, {part}: \"{}\"", text[tag.range.clone()].trim());
            match lines_in(snapshot, file) {
                Some(count) => check_range(&what, tag.start, tag.end, file, count, problems),
                None => problems.push(format!("{what}: \"{file}\" doesn't exist at head")),
            }
        }
    }
    if segment.summary.as_deref().is_none_or(|summary| summary.trim().is_empty()) {
        problems.push(format!("{name}: \"summary\" is missing or empty"));
    }
    if let Some(example) = &segment.example {
        check_example(example, &format!("{name}: example"), problems);
    }
    check_findings(segment, name, problems);
}

pub fn check_example(example: &Example, name: &str, problems: &mut Vec<String>) {
    for (field, text) in [("case", &example.case), ("before", &example.before), ("after", &example.after)] {
        if text.trim().is_empty() {
            problems.push(format!("{name} \"{field}\" is empty. Use \"example\": null if there is no example."));
        }
    }
}

/// The findings list must match the labels in the review text, since the app shows both.
fn check_findings(segment: &Segment, name: &str, problems: &mut Vec<String>) {
    let Some(findings) = &segment.findings else {
        problems.push(format!("{name}: \"findings\" is missing. Use [] when the change looks right."));
        return;
    };
    for finding in findings.iter().filter(|finding| finding.summary.trim().is_empty()) {
        problems.push(format!("{name}: a {:?} finding has an empty summary", finding.kind));
    }
    let text = segment.review.to_lowercase();
    if text.contains("looks right") && findings.iter().any(|f| f.kind != FindingKind::Nit && !f.existed_before) {
        problems.push(format!("{name}: the review says \"Looks right\" but lists a bug, risk or question. Drop \"Looks right\"."));
    }
    if text.contains("existed before this mr") != findings.iter().any(|f| f.existed_before) {
        problems.push(format!(
            "{name}: mark a finding \"existed_before\": true exactly when the text says \"(existed before this MR)\""
        ));
    }
    for kind in [FindingKind::Bug, FindingKind::Risk, FindingKind::Question, FindingKind::Nit] {
        let label = format!("**{kind:?}");
        let in_text = segment.review.contains(&label);
        let in_list = findings.iter().any(|finding| finding.kind == kind);
        if in_text && !in_list {
            problems.push(format!("{name}: the review text has a \"{label}\" that \"findings\" doesn't list"));
        }
        if in_list && !in_text {
            problems.push(format!("{name}: \"findings\" lists a {kind:?}, but the review text has no \"{label}:**\""));
        }
    }
}

/// Every changed line (except blank ones) must be in exactly one segment.
fn check_coverage(snapshot: &Snapshot, segments: &[Segment], problems: &mut Vec<String>) {
    for file in snapshot.files.iter().filter(|file| file.status != Status::Binary) {
        let mut uncovered = vec![];
        let mut twice = vec![];
        for row in rows(file).iter().filter(|row| row.kind != Kind::Same && !row.text.trim().is_empty()) {
            let covering: Vec<usize> = segments
                .iter()
                .enumerate()
                .filter(|(_, s)| s.file == file.path && s.lines[0] <= row.line && row.line <= s.lines[1])
                .map(|(index, _)| index + 1)
                .collect();
            let marker = if row.kind == Kind::Added { '+' } else { '-' };
            let sample = format!("{marker} {}", row.text.trim());
            match covering.len() {
                0 => uncovered.push((row.line, vec![], sample)),
                1 => {}
                _ => twice.push((row.line, covering, sample)),
            }
        }
        for (start, end, _, sample) in runs(&uncovered) {
            problems.push(format!("not covered: {} {} (starts with \"{sample}\")", file.path, lines(start, end)));
        }
        for (start, end, covering, _) in runs(&twice) {
            let covering: Vec<String> = covering.iter().map(usize::to_string).collect();
            problems.push(format!(
                "covered twice: {} {} (segments {})",
                file.path,
                lines(start, end),
                covering.join(" and ")
            ));
        }
    }
}

/// How many lines a file has at head, whether it's changed or only read for context.
fn lines_in(snapshot: &Snapshot, path: &str) -> Option<usize> {
    match snapshot.file(path) {
        Some(file) if file.status == Status::Binary => None,
        Some(file) => Some(line_count(&rows(file))),
        None => snapshot.extra_files.get(path).map(|text| text.lines().count()),
    }
}

fn check_range(what: &str, start: usize, end: usize, file: &str, count: usize, problems: &mut Vec<String>) {
    if start == 0 || start > end {
        problems.push(format!("{what}: should be a range like [10, 20], starting at 1"));
    } else if end > count {
        problems.push(format!("{what}: goes past the end of {file} ({count} lines)"));
    }
}

/// Group (line, segments, sample) items into runs of consecutive lines with the same segments.
/// Returns (first line, last line, segments, sample of the first line).
fn runs(items: &[(usize, Vec<usize>, String)]) -> Vec<(usize, usize, Vec<usize>, String)> {
    let mut runs: Vec<(usize, usize, Vec<usize>, String)> = vec![];
    for (line, segments, sample) in items {
        match runs.last_mut() {
            Some(run) if *line <= run.1 + 1 && run.2 == *segments => run.1 = *line,
            _ => runs.push((*line, *line, segments.clone(), sample.clone())),
        }
    }
    runs
}

fn lines(start: usize, end: usize) -> String {
    if start == end { format!("line {start}") } else { format!("lines {start}-{end}") }
}
