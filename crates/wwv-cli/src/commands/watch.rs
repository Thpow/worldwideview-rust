//! Rust translation of upstream `scripts/watch-local-plugins.mjs`.
//! Watches `local-plugins/` and re-runs the sync pipeline after a 500ms quiet
//! window, coalescing changes that arrive while a sync is in progress.

use clap::Args;
use notify::{RecursiveMode, Watcher};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::Duration;

use crate::commands::sync::sync_all;

#[derive(Args)]
pub struct WatchArgs {}

const LOCAL_PLUGINS_DIR: &str = "local-plugins";
const DEBOUNCE: Duration = Duration::from_millis(500);

/// Upstream ignores build artifacts and git internals by filename substring.
fn is_relevant(filename: &str) -> bool {
    if filename.is_empty() {
        return false;
    }
    !(filename.contains("dist")
        || filename.contains("node_modules")
        || filename.ends_with(".map")
        || filename.contains(".git"))
}

/// Pulls plugin slugs out of changed paths (`aviation/src/index.ts` → `aviation`).
fn summarize_changed_plugins(files: &[String]) -> Vec<String> {
    let mut slugs = BTreeSet::new();
    for f in files {
        if let Some(head) = f.split(['\\', '/']).next() {
            if !head.is_empty() {
                slugs.insert(head.to_string());
            }
        }
    }
    slugs.into_iter().collect()
}

/// Reduce a notify event path to a `local-plugins/`-relative string like
/// upstream's `fs.watch` filenames (`aviation/src/index.ts`).
fn rel_name(local_root: &Path, path: &Path) -> Option<String> {
    if let Ok(rel) = path.strip_prefix(local_root) {
        return Some(rel.to_string_lossy().to_string());
    }
    let s = path.to_string_lossy().replace('\\', "/");
    Some(
        s.split_once("local-plugins/")
            .map(|(_, tail)| tail.to_string())
            .unwrap_or(s),
    )
}

pub fn run(_args: WatchArgs) {
    let local_root = PathBuf::from(LOCAL_PLUGINS_DIR);
    if !local_root.exists() {
        let _ = std::fs::create_dir_all(&local_root);
    }

    let (tx, rx) = mpsc::channel::<PathBuf>();
    let mut watcher =
        match notify::recommended_watcher(move |res: Result<notify::Event, notify::Error>| {
            if let Ok(event) = res {
                for path in event.paths {
                    let _ = tx.send(path);
                }
            }
        }) {
            Ok(w) => w,
            Err(err) => {
                eprintln!("[watch] Failed to start watcher: {err}");
                std::process::exit(1);
            }
        };
    if let Err(err) = watcher.watch(&local_root, RecursiveMode::Recursive) {
        eprintln!("[watch] Failed to watch {LOCAL_PLUGINS_DIR}: {err}");
        std::process::exit(1);
    }

    println!("[watch] Starting initial sync...");
    let stats = sync_all();
    println!(
        "[watch] \u{2728} Hot-reload ready ({} rebuilt, {} cached{})",
        stats.built,
        stats.cached,
        if stats.failed > 0 {
            format!(", {} failed", stats.failed)
        } else {
            String::new()
        }
    );

    let canonical_root = local_root.canonicalize().unwrap_or(local_root.clone());
    let mut pending: Vec<String> = Vec::new();
    loop {
        // Block for the first relevant change.
        let first = loop {
            match rx.recv() {
                Ok(path) => {
                    if let Some(name) = rel_name(&canonical_root, &path) {
                        if is_relevant(&name) {
                            break name;
                        }
                    }
                }
                Err(_) => return,
            }
        };
        pending.push(first);

        // Drain until the channel is quiet for the debounce window.
        loop {
            match rx.recv_timeout(DEBOUNCE) {
                Ok(path) => {
                    if let Some(name) = rel_name(&canonical_root, &path) {
                        if is_relevant(&name) {
                            pending.push(name);
                        }
                    }
                }
                Err(mpsc::RecvTimeoutError::Timeout) => break,
                Err(mpsc::RecvTimeoutError::Disconnected) => return,
            }
        }

        let changed = summarize_changed_plugins(&pending);
        pending.clear();
        let label = if changed.is_empty() {
            "pending changes".to_string()
        } else if changed.len() <= 3 {
            changed.join(", ")
        } else {
            format!("{} (+{} more)", changed[..3].join(", "), changed.len() - 3)
        };
        println!("\n[watch] \u{1f504} Change detected in: {label}");
        let stats = sync_all();
        println!(
            "[watch] \u{2728} Hot-reload ready ({} rebuilt, {} cached{})",
            stats.built,
            stats.cached,
            if stats.failed > 0 {
                format!(", {} failed", stats.failed)
            } else {
                String::new()
            }
        );
    }
}
