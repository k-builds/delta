//! Delta's core: turn a merge request into a Snapshot, check a review against it, and render it.
//!
//! Flow: a source (`github`, `gitlab`, `local`) builds a `Snapshot` (old and new content of every
//! changed file). Everything after that (`diff_text` for the agent, `validate`, `review`,
//! `render` for the app) works on the snapshot alone.

pub mod config;
pub mod diff;
pub mod diff_text;
pub mod github;
pub mod gitlab;
mod http;
pub mod link;
pub mod local;
pub mod render;
pub mod review;
pub mod snapshot;
pub mod validate;

use std::path::PathBuf;

/// Errors are plain sentences: they go straight to the coding agent or the app's user.
pub type Result<T> = std::result::Result<T, String>;

/// Where Delta keeps its files. `DELTA_HOME` overrides it (used by tests).
pub fn delta_dir() -> PathBuf {
    match std::env::var_os("DELTA_HOME") {
        Some(dir) => PathBuf::from(dir),
        None => dirs::home_dir().expect("no home directory").join(".delta"),
    }
}
