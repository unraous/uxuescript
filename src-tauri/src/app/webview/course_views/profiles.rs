use super::{CourseViews, startup_order};
use crate::config::{CONFIG, Config};
use anyhow::{Context, Result};
use std::collections::HashSet;
#[cfg(any(not(target_os = "macos"), test))]
use std::path::Path;
use tauri::{Manager, WebviewBuilder, Window};
use uuid::Uuid;

#[cfg(not(target_os = "macos"))]
fn root(window: &Window) -> Result<std::path::PathBuf> {
    Ok(window.path().app_local_data_dir()?.join("webviews"))
}

pub(super) fn configure(
    _window: &Window,
    builder: WebviewBuilder<tauri::Wry>,
    id: Uuid,
) -> Result<WebviewBuilder<tauri::Wry>> {
    #[cfg(target_os = "macos")]
    let builder = builder.data_store_identifier(*id.as_bytes());

    #[cfg(not(target_os = "macos"))]
    let builder = builder.data_directory(root(_window)?.join(id.to_string()));

    Ok(builder)
}

#[derive(Default, Debug, PartialEq)]
struct CleanupStats {
    kept: usize,
    removed: usize,
    failed: usize,
}

impl CleanupStats {
    fn record(&mut self, id: Uuid, result: Result<(), impl std::fmt::Display>) {
        match result {
            Ok(()) => self.removed += 1,
            Err(error) => {
                self.failed += 1;
                log::warn!("[profiles] [{id}] 清理失败，下次正常退出重试: {error}");
            }
        }
    }
}

#[cfg(target_os = "macos")]
async fn cleanup(window: &Window, keep: HashSet<Uuid>) -> Result<CleanupStats> {
    let mut stats = CleanupStats::default();
    let app = window.app_handle();
    for bytes in app.fetch_data_store_identifiers().await? {
        let id = Uuid::from_bytes(bytes);
        if keep.contains(&id) {
            stats.kept += 1;
            continue;
        }
        stats.record(id, app.remove_data_store(bytes).await);
    }
    Ok(stats)
}

#[cfg(any(not(target_os = "macos"), test))]
fn cleanup_directories(root: &Path, keep: &HashSet<Uuid>) -> Result<CleanupStats> {
    let mut stats = CleanupStats::default();
    let metadata = match root.symlink_metadata() {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(stats),
        Err(error) => return Err(error.into()),
    };
    anyhow::ensure!(
        metadata.is_dir(),
        "账号存储路径不是目录: {}",
        root.display()
    );
    for entry in std::fs::read_dir(root)? {
        let entry = entry?;
        if !entry.file_type()?.is_dir() {
            continue;
        }
        let name = entry.file_name();
        let Some(id) = name.to_str().and_then(|s| Uuid::parse_str(s).ok()) else {
            continue;
        };
        // Only remove directories with the exact naming format used by configure.
        if name != id.to_string().as_str() {
            continue;
        }
        if keep.contains(&id) {
            stats.kept += 1;
            continue;
        }
        stats.record(id, std::fs::remove_dir_all(entry.path()));
    }
    Ok(stats)
}

#[cfg(not(target_os = "macos"))]
async fn cleanup(window: &Window, keep: HashSet<Uuid>) -> Result<CleanupStats> {
    let root = root(window)?;
    tokio::task::spawn_blocking(move || cleanup_directories(&root, &keep)).await?
}

fn save_accounts(config: &Config) -> Result<HashSet<Uuid>> {
    // Only use a complete, restorable account list as the deletion boundary.
    let ids = startup_order(&config.tabs.lock())?;
    config.save().context("保存配置失败，跳过清理")?;
    Ok(ids.into_iter().collect())
}

impl CourseViews {
    pub async fn save_on_exit(&self, window: &Window, cleanup_profiles: bool) -> Result<()> {
        // Wait for a pending open/close and keep the saved UUIDs stable through cleanup.
        let _change = self.changes.lock().await;
        let keep = save_accounts(&CONFIG)?;
        if cleanup_profiles {
            let start = std::time::Instant::now();
            let saved = keep.len();
            let stats = cleanup(window, keep).await.context("清理账号存储失败")?;
            log::info!(
                "[profiles] 配置账号 {saved}，保留 {}，已清理 {}，失败 {}，耗时 {} ms",
                stats.kept,
                stats.removed,
                stats.failed,
                start.elapsed().as_millis()
            );
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "../../../../tests/unit/app/course_views/profiles.rs"]
mod tests;
