use super::{CourseViews, Layers, TabsConfig, startup_order, view};
use crate::config::{CONFIG, Config};
use anyhow::{Context, Result};
use std::collections::HashSet;
#[cfg(any(not(target_os = "macos"), test))]
use std::path::Path;
use tauri::{Manager, WebviewBuilder, Window};
use tokio::sync::mpsc::UnboundedSender;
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
                log::warn!("[profiles] [{id}] 清理失败: {error}");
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

async fn cleanup_after_close(window: &Window, id: Uuid) -> Result<()> {
    // WebKit's network process and WebView2 can retain a profile briefly after close.
    let keep = HashSet::from([id]);
    for delay in [0, 100, 300, 600, 1000] {
        if delay != 0 {
            tokio::time::sleep(std::time::Duration::from_millis(delay)).await;
        }
        let stats = cleanup(window, keep.clone()).await?;
        if stats.failed == 0 {
            return Ok(());
        }
    }
    anyhow::bail!("部分账号存储清理失败，正常退出时重试")
}

fn save_accounts(config: &Config) -> Result<HashSet<Uuid>> {
    // Only use a complete, restorable account list as the deletion boundary.
    let ids = startup_order(&config.tabs.lock())?;
    config.save().context("保存配置失败，跳过清理")?;
    Ok(ids.into_iter().collect())
}

// The local UI and both masks share the default store. Wry's clear_all_browsing_data
// returns before the native callback, so wait for completion before reporting success.
#[cfg(target_os = "macos")]
fn clear_default(
    _: tauri::webview::PlatformWebview,
    done: UnboundedSender<Result<()>>,
) -> Result<()> {
    use objc2_web_kit::WKWebsiteDataStore;
    let main = objc2::MainThreadMarker::new().context("清理必须在主线程执行")?;
    let handler = block2::RcBlock::new(move || {
        let _ = done.send(Ok(()));
    });
    // SAFETY: with_webview runs on the main thread and WebKit copies the completion block.
    unsafe {
        WKWebsiteDataStore::defaultDataStore(main)
            .removeDataOfTypes_modifiedSince_completionHandler(
                &WKWebsiteDataStore::allWebsiteDataTypes(main),
                &objc2_foundation::NSDate::dateWithTimeIntervalSince1970(0.0),
                &handler,
            );
    }
    Ok(())
}

#[cfg(windows)]
fn clear_default(
    webview: tauri::webview::PlatformWebview,
    done: UnboundedSender<Result<()>>,
) -> Result<()> {
    use webview2_com::{
        ClearBrowsingDataCompletedHandler,
        Microsoft::Web::WebView2::Win32::{ICoreWebView2_13, ICoreWebView2Profile2},
    };
    use windows::core::Interface;
    // SAFETY: access the controller only on its owning thread inside with_webview.
    unsafe {
        webview
            .controller()
            .CoreWebView2()?
            .cast::<ICoreWebView2_13>()?
            .Profile()?
            .cast::<ICoreWebView2Profile2>()?
            .ClearBrowsingDataAll(&ClearBrowsingDataCompletedHandler::create(Box::new(
                move |status| {
                    let _ = done.send(status.map_err(Into::into));
                    Ok(())
                },
            )))?;
    }
    Ok(())
}

#[cfg(target_os = "linux")]
fn clear_default(
    webview: tauri::webview::PlatformWebview,
    done: UnboundedSender<Result<()>>,
) -> Result<()> {
    use webkit2gtk::{WebContextExt, WebViewExt, WebsiteDataManagerExtManual, WebsiteDataTypes};
    let manager = webview
        .inner()
        .context()
        .and_then(|ctx| ctx.website_data_manager())
        .context("无法访问 WebKit 站点数据")?;
    manager.clear(
        WebsiteDataTypes::ALL,
        gtk::glib::TimeSpan::from_seconds(0),
        None::<&gtk::gio::Cancellable>,
        move |status| {
            let _ = done.send(status.map_err(Into::into));
        },
    );
    Ok(())
}

async fn clear_local(window: &Window) -> Result<()> {
    let (done, mut result) = tokio::sync::mpsc::unbounded_channel();
    window
        .get_webview("main")
        .context("未找到主界面")?
        .with_webview(move |webview| {
            if let Err(error) = clear_default(webview, done.clone()) {
                let _ = done.send(Err(error));
            }
        })?;
    tokio::time::timeout(std::time::Duration::from_secs(30), result.recv())
        .await
        .context("清理本地存储超时")?
        .context("清理本地存储未返回结果")?
}

impl CourseViews {
    pub async fn reset(&self, window: &Window, factory: bool) -> Result<()> {
        let _change = self.changes.lock().await;
        let old = startup_order(&CONFIG.tabs.lock())?
            .into_iter()
            .map(|id| view(window, id))
            .collect::<Result<Vec<_>>>()?;
        let tabs = TabsConfig::default();
        let id = tabs.active;
        let home = if factory {
            super::super::select_home_url(crate::config::general::GeneralConfig::default().old_home)
        } else {
            super::super::home_url()
        };
        let layers = window.state::<Layers>();
        // Stage the replacement outside the tab strip, even when all ten slots are used.
        let target = self.stage(window, id, home).await?;
        if let Err(error) = target
            .show()
            .map_err(anyhow::Error::from)
            .and_then(|_| CONFIG.reset(tabs, factory))
        {
            self.runtimes.lock().remove(&id);
            layers
                .close(&target)
                .await
                .context("重置失败，回收新账号失败")?;
            return Err(error);
        }
        self.runtimes.lock().retain(|key, _| *key == id);
        self.notify_tabs(window);
        let mut failures = Vec::new();
        for previous in old {
            if let Err(error) = layers.close(&previous).await {
                failures.push(format!("关闭 {} 失败: {error}", previous.label()));
            }
        }
        if let Err(error) = clear_local(window).await {
            failures.push(format!("清理本地存储失败: {error}"));
        }
        if let Err(error) = cleanup_after_close(window, id).await {
            failures.push(format!("清理账号存储失败: {error}"));
        }
        anyhow::ensure!(
            failures.is_empty(),
            "配置已保存，部分清理失败：{}",
            failures.join("；")
        );
        Ok(())
    }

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
