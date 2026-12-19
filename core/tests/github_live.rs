//! Talks to the real GitHub API, so it only runs when asked:
//! cargo test -p delta-core --test github_live -- --ignored

use delta_core::github;
use delta_core::snapshot::Status;

#[test]
#[ignore]
fn snapshot_of_a_public_pull_request() {
    let url = "https://github.com/spring-projects/spring-framework/pull/37859";
    let snapshot = github::snapshot("github.com", "spring-projects/spring-framework", 37859, url).unwrap();

    assert_eq!(snapshot.base, "4017fb9d5a63a7562166555353e133f6c4564c50");
    assert_eq!(snapshot.head, "6ccef6de943b0fd0b7679d4c67bb2dbd81b070cd");
    assert_eq!(snapshot.target_branch, "main");
    assert_eq!(snapshot.files.len(), 4);
    assert!(snapshot.files.iter().all(|file| file.status == Status::Modified));
    assert!(snapshot.files[2].new.contains("final void handleAsyncError("));
}
