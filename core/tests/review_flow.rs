//! The whole flow on a real (temporary) git repo: snapshot → agent text → submit → render.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Once;

use delta_core::render::{Block, render};
use delta_core::review::{Example, Finding, FindingKind, Review, Segment, submit};
use delta_core::{diff_text, local};

const OLD: &str = "class Greeter {\n    void greet() {\n        print(\"hi\");\n    }\n}\n";
const NEW: &str = "class Greeter {\n    void greet() {\n        print(message());\n    }\n\n    String message() {\n        return \"hi\";\n    }\n}\n";

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("delta-test-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn git(repo: &Path, args: &[&str]) {
    let status = Command::new("git").arg("-C").arg(repo).args(args).status().unwrap();
    assert!(status.success(), "git {args:?} failed");
}

/// A repo where branch "feature" changes Greeter.java compared to "main".
fn repo_with_feature_branch(name: &str) -> PathBuf {
    static DELTA_HOME: Once = Once::new();
    // SAFETY: set once, before any test reads it.
    DELTA_HOME.call_once(|| unsafe { std::env::set_var("DELTA_HOME", temp_dir("home")) });

    let repo = temp_dir(name);
    git(&repo, &["init", "-q", "-b", "main"]);
    git(&repo, &["config", "user.email", "test@example.com"]);
    git(&repo, &["config", "user.name", "Test"]);
    std::fs::write(repo.join("Greeter.java"), OLD).unwrap();
    std::fs::write(repo.join("Other.java"), "class Other {}\n").unwrap();
    git(&repo, &["add", "."]);
    git(&repo, &["commit", "-q", "-m", "first"]);
    git(&repo, &["checkout", "-q", "-b", "feature"]);
    std::fs::write(repo.join("Greeter.java"), NEW).unwrap();
    git(&repo, &["commit", "-q", "-am", "extract message()"]);
    repo
}

fn segment(lines: [usize; 2], change: &str) -> Segment {
    Segment {
        title: "Step".into(),
        summary: Some("Does a step.".into()),
        file: "Greeter.java".into(),
        lines,
        context: "Context.".into(),
        change: change.into(),
        review: "**Looks right.**".into(),
        example: None,
        findings: Some(vec![]),
    }
}

#[test]
fn findings_must_match_the_review_text() {
    let repo = repo_with_feature_branch("findings");
    let snapshot = local::snapshot(repo.to_str().unwrap(), "main").unwrap();
    snapshot.save().unwrap();
    let submit_with = |review: &str, findings: Option<Vec<Finding>>| {
        submit(&snapshot.id, "Title", "Why.", None, vec![Segment { review: review.into(), findings, ..segment([1, 9], "Text.") }])
    };
    let risk = Finding { kind: FindingKind::Risk, summary: "It can fail.".into(), existed_before: false };
    let old_risk = Finding { existed_before: true, ..risk.clone() };

    let missing = submit_with("**Looks right.**", None).unwrap_err();
    assert_eq!(missing, vec!["segment 1: \"findings\" is missing. Use [] when the change looks right."]);
    assert!(submit_with("**Risk:** it can fail.", Some(vec![])).unwrap_err()[0].contains("doesn't list"));
    assert!(submit_with("**Looks right.**", Some(vec![risk.clone()])).unwrap_err().iter().any(|e| e.contains("lists a Risk")));
    let mixed = submit_with("**Looks right.** **Risk:** it can fail.", Some(vec![risk.clone()])).unwrap_err();
    assert!(mixed[0].contains("Drop \"Looks right\""));
    let nit = Finding { kind: FindingKind::Nit, summary: "Rename it.".into(), existed_before: false };
    assert!(submit_with("**Looks right.** **Nit:** rename it.", Some(vec![nit])).is_ok());

    let old_text = "**Looks right.** **Risk (existed before this MR):** it can fail.";
    assert!(submit_with(old_text, Some(vec![risk.clone()])).unwrap_err().iter().any(|e| e.contains("existed_before")));
    let review = submit_with(old_text, Some(vec![old_risk.clone()])).unwrap();
    assert_eq!(render(&review).segments[0].findings, Some(vec![old_risk]));

    // A review saved before findings, summaries and overviews existed still opens.
    let mut old = serde_json::to_value(&review).unwrap();
    old["segments"][0].as_object_mut().unwrap().remove("findings");
    old["segments"][0].as_object_mut().unwrap().remove("summary");
    old["segments"][0].as_object_mut().unwrap().remove("example");
    old.as_object_mut().unwrap().remove("overview");
    let old = serde_json::from_value::<Review>(old).unwrap();
    assert!(old.segments[0].findings.is_none() && old.segments[0].summary.is_none() && old.overview.is_none());
}

#[test]
fn overview_and_summaries_are_required() {
    let repo = repo_with_feature_branch("overview");
    let snapshot = local::snapshot(repo.to_str().unwrap(), "main").unwrap();
    snapshot.save().unwrap();

    let no_summary = Segment { summary: None, ..segment([1, 9], "Text.") };
    let problems = submit(&snapshot.id, "Title", " ", None, vec![no_summary]).unwrap_err();
    assert_eq!(problems, vec!["\"overview\" is empty", "segment 1: \"summary\" is missing or empty"]);

    let example = Example { case: "calling `greet()`".into(), before: " ".into(), after: "Prints hi".into() };
    let empty_before = Segment { example: Some(example.clone()), ..segment([1, 9], "Text.") };
    let problems = submit(&snapshot.id, "Title", "Why.", Some(example.clone()), vec![empty_before]).unwrap_err();
    let empty = "\"before\" is empty. Use \"example\": null if there is no example.";
    assert_eq!(problems, vec![format!("segment 1: example {empty}"), format!("example {empty}")]);

    let example = Example { before: "Prints hello".into(), ..example };
    let with_example = Segment { example: Some(example.clone()), ..segment([1, 9], "Text.") };
    let review = submit(&snapshot.id, "Title", "Adds a greeting.", Some(example.clone()), vec![with_example]).unwrap();
    let rendered = render(&review);
    assert_eq!(rendered.overview.as_deref(), Some("Adds a greeting."));
    assert_eq!(rendered.example.as_ref(), Some(&example));
    assert_eq!(rendered.segments[0].summary.as_deref(), Some("Does a step."));
    assert_eq!(rendered.segments[0].example, Some(example));
}

#[test]
fn local_branch_snapshot_and_agent_text() {
    let repo = repo_with_feature_branch("snapshot");
    let snapshot = local::snapshot(repo.to_str().unwrap(), "main").unwrap();

    assert_eq!(snapshot.source_branch, "feature");
    assert_eq!(snapshot.files.len(), 1);
    let text = diff_text::mr_text(&snapshot, &[]);
    assert!(text.contains("## Greeter.java (modified, +5 −1)"), "{text}");
    assert!(text.contains("-     3          print(\"hi\");"), "{text}");
    assert!(text.contains("+     3          print(message());"), "{text}");
    assert!(text.contains("+     6      String message() {"), "{text}");
}

#[test]
fn submit_reports_every_problem_then_saves_a_good_review() {
    let repo = repo_with_feature_branch("submit");
    let snapshot = local::snapshot(repo.to_str().unwrap(), "main").unwrap();
    snapshot.save().unwrap();

    // Only covers the call site, has a bad @code range, and points at a missing file.
    let bad = vec![segment([3, 3], "@code 1-99\n\n@code Missing.java 1-2")];
    let problems = submit(&snapshot.id, "Title", "Why.", None, bad).unwrap_err();
    assert!(problems.iter().any(|p| p.contains("goes past the end of Greeter.java (9 lines)")), "{problems:#?}");
    assert!(problems.iter().any(|p| p.contains("\"Missing.java\" doesn't exist at head")), "{problems:#?}");
    // Like git, the diff adds the closing brace at line 4 and keeps the old one at line 8.
    assert!(problems.iter().any(|p| p.starts_with("not covered: Greeter.java lines 6-7")), "{problems:#?}");

    let good = vec![
        segment([5, 9], "New method:\n\n@code 6-8"),
        segment([1, 4], "@code 3-3\n\nUses it.\n\n@code Other.java 1-1"),
    ];
    let review = submit(&snapshot.id, "Extract message()", "Why.", None, good).unwrap();
    assert_eq!(review.id, format!("local-{}-feature-main", repo.file_name().unwrap().to_str().unwrap()));

    let rendered = render(&review);
    match &rendered.segments[1].change[..] {
        [Block::Code { diff: true, rows, .. }, Block::Markdown { text }, Block::Code { diff: false, .. }] => {
            assert_eq!(rows.len(), 2); // the removed and the added print line
            assert_eq!(text, "Uses it.");
        }
        other => panic!("unexpected blocks: {other:#?}"),
    }

    // Segment 1 shows all its changes except a blank line. Segment 2 leaves out the brace at line 4.
    assert!(rendered.segments[0].hidden.is_empty(), "{:#?}", rendered.segments[0].hidden);
    match &rendered.segments[1].hidden[..] {
        [Block::Code { diff: true, rows, .. }] => {
            assert_eq!(rows.iter().map(|row| row.line).collect::<Vec<_>>(), vec![4]);
        }
        other => panic!("unexpected hidden blocks: {other:#?}"),
    }

    Review::delete(&review.id).unwrap();
    assert!(Review::load(&review.id).is_err());
    assert!(Review::delete(&review.id).is_err());
}

#[test]
fn new_commits_make_a_snapshot_outdated() {
    let repo = repo_with_feature_branch("outdated");
    let snapshot = local::snapshot(repo.to_str().unwrap(), "main").unwrap();
    assert!(!snapshot.is_outdated().unwrap());

    // Commits on other branches don't matter, even when they're checked out.
    git(&repo, &["checkout", "-q", "-b", "unrelated"]);
    git(&repo, &["commit", "-q", "--allow-empty", "-m", "unrelated"]);
    assert!(!snapshot.is_outdated().unwrap());

    git(&repo, &["checkout", "-q", "feature"]);
    git(&repo, &["commit", "-q", "--allow-empty", "-m", "more work"]);
    assert!(snapshot.is_outdated().unwrap());

    git(&repo, &["checkout", "-q", "main"]);
    git(&repo, &["branch", "-q", "-D", "feature"]);
    assert!(snapshot.is_outdated().is_err());
}

#[test]
fn hidden_changes_skip_shown_lines_and_join_close_ones() {
    let repo = repo_with_feature_branch("hidden");
    let snapshot = local::snapshot(repo.to_str().unwrap(), "main").unwrap();
    snapshot.save().unwrap();
    let hidden_lines = |change: &str| -> Vec<Vec<usize>> {
        let review = submit(&snapshot.id, "Title", "Why.", None, vec![segment([1, 9], change)]).unwrap();
        let blocks = render(&review).segments.remove(0).hidden;
        blocks
            .iter()
            .map(|block| match block {
                Block::Code { rows, .. } => rows.iter().map(|row| row.line).collect(),
                other => panic!("hidden should only be code: {other:#?}"),
            })
            .collect()
    };

    // Line 3 appears twice: the removed and the added print line.
    assert_eq!(hidden_lines("No code."), vec![vec![3, 3, 4, 5, 6, 7]]);
    assert_eq!(hidden_lines("@code 4-6"), vec![vec![3, 3], vec![7]]);
    // Code shown from another file doesn't count, even at the same line numbers.
    assert_eq!(hidden_lines("@code Other.java 1-1\n\n@code 3-7"), Vec::<Vec<usize>>::new());
}
