//! The Delta app's Rust side: a few commands that read reviews and settings through delta-core,
//! and a folder watcher that tells the window when a review arrives.

use std::sync::Mutex;

use delta_core::config::{self, HostStatus};
use delta_core::render::{RenderedReview, render};
use delta_core::review::{Review, Summary};
use notify::{EventKindMask, RecommendedWatcher, RecursiveMode, Watcher};
use tauri::{AppHandle, Emitter, Manager};

// Commands are async so Tauri runs them off the main thread and the window stays responsive.

#[tauri::command]
async fn list_reviews() -> Vec<Summary> {
    Review::list()
}

#[tauri::command]
async fn open_review(id: String) -> Result<RenderedReview, String> {
    Review::load(&id).map(|review| render(&review))
}

/// Whether the MR has new commits since the review. Asks GitHub, GitLab or git.
#[tauri::command]
async fn is_outdated(id: String) -> Result<bool, String> {
    // Blocking HTTP isn't allowed on the async runtime's own threads.
    tauri::async_runtime::spawn_blocking(move || Review::load(&id)?.snapshot.is_outdated())
        .await
        .map_err(|e| e.to_string())?
}

/// The folder watcher notices, so the sidebar updates by itself.
#[tauri::command]
async fn delete_review(id: String) -> Result<(), String> {
    Review::delete(&id)
}

#[tauri::command]
async fn list_hosts() -> Vec<HostStatus> {
    config::hosts()
}

/// An empty token removes the host's token.
#[tauri::command]
async fn save_token(host: String, token: String) -> Result<(), String> {
    config::set_token(&host, &token)
}

/// Emit "reviews-changed" whenever a file in ~/.delta/reviews changes.
fn watch_reviews(app: AppHandle) -> notify::Result<RecommendedWatcher> {
    let dir = delta_core::delta_dir().join("reviews");
    std::fs::create_dir_all(&dir)?;
    // CORE leaves out reads. Linux reports them, so Delta's own reads would trigger endless reloads.
    let config = notify::Config::default().with_event_kinds(EventKindMask::CORE);
    let on_change = move |_| {
        let _ = app.emit("reviews-changed", ());
    };
    let mut watcher = RecommendedWatcher::new(on_change, config)?;
    watcher.watch(&dir, RecursiveMode::NonRecursive)?;
    Ok(watcher)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let watcher = watch_reviews(app.handle().clone())?;
            app.manage(Mutex::new(watcher)); // kept alive for as long as the app runs
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            list_reviews,
            open_review,
            is_outdated,
            delete_review,
            list_hosts,
            save_token
        ])
        .run(tauri::generate_context!())
        .expect("error while running Delta");
}
