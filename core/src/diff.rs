//! A changed file as rows: the whole file, with the MR's changes inline.

use serde::Serialize;
use similar::{Algorithm, ChangeTag, TextDiff};

use crate::snapshot::{FileChange, Status};

#[derive(Serialize, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Same,
    Added,
    Removed,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Row {
    pub kind: Kind,
    /// Line number in the NEW file. A removed line gets the number of the new line that now
    /// sits in its place, so a line range also covers what was removed there.
    pub line: usize,
    pub text: String,
}

pub fn rows(file: &FileChange) -> Vec<Row> {
    match file.status {
        Status::Binary => vec![],
        // A deleted file has no new lines, so it keeps its old numbers.
        Status::Deleted => numbered(&file.old, Kind::Removed),
        _ => diff_rows(&file.old, &file.new),
    }
}

/// Every line of `text` as one kind of row, numbered from 1.
pub fn numbered(text: &str, kind: Kind) -> Vec<Row> {
    text.lines()
        .enumerate()
        .map(|(index, line)| Row { kind, line: index + 1, text: line.to_string() })
        .collect()
}

pub fn line_count(rows: &[Row]) -> usize {
    rows.iter().map(|row| row.line).max().unwrap_or(0)
}

fn diff_rows(old: &str, new: &str) -> Vec<Row> {
    let diff = TextDiff::configure().algorithm(Algorithm::Myers).diff_lines(old, new);
    let mut rows = vec![];
    let mut next_new_line = 1;
    for change in diff.iter_all_changes() {
        let text = change.value().trim_end_matches(['\n', '\r']).to_string();
        let kind = match change.tag() {
            ChangeTag::Equal => Kind::Same,
            ChangeTag::Insert => Kind::Added,
            ChangeTag::Delete => Kind::Removed,
        };
        rows.push(Row { kind, line: next_new_line, text });
        if kind != Kind::Removed {
            next_new_line += 1;
        }
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(kind: Kind, line: usize, text: &str) -> Row {
        Row { kind, line, text: text.to_string() }
    }

    #[test]
    fn removed_lines_take_the_number_of_the_new_line_in_their_place() {
        let rows = diff_rows("keep\nold one\nold two\nkeep\n", "keep\nnew\nkeep\nadded\n");
        assert_eq!(
            rows,
            vec![
                row(Kind::Same, 1, "keep"),
                row(Kind::Removed, 2, "old one"),
                row(Kind::Removed, 2, "old two"),
                row(Kind::Added, 2, "new"),
                row(Kind::Same, 3, "keep"),
                row(Kind::Added, 4, "added"),
            ]
        );
    }

    #[test]
    fn deleted_files_keep_their_old_numbers() {
        let file = FileChange {
            path: "a.txt".into(),
            old_path: None,
            status: Status::Deleted,
            old: "one\ntwo\n".into(),
            new: String::new(),
        };
        assert_eq!(rows(&file), vec![row(Kind::Removed, 1, "one"), row(Kind::Removed, 2, "two")]);
    }
}
