mod navigation;
mod runtime;
mod tabs;

use super::layer::{COURSE, Layers, WebviewLayer};
use crate::config::{
    CONFIG,
    tabs::{Tab, TabsConfig},
};
use crate::core::{
    script::{include_script, load_on},
    url::{Type, classify},
};
use anyhow::{Context, Result};
use parking_lot::Mutex;
pub(crate) use runtime::CourseRuntime;
use std::collections::HashMap;
pub use tabs::CourseTabs;
use tabs::{after_close, check_open, index, startup_order};
use tauri::{
    Manager, Webview, WebviewBuilder, WebviewUrl, Window, utils::config::BackgroundThrottlingPolicy,
};
use uuid::Uuid;

const PREFIX: &str = "third-party-";

fn label(id: Uuid) -> String {
    format!("{PREFIX}{id}")
}

pub(crate) fn course_id(label: &str) -> Option<Uuid> {
    Uuid::try_parse(label.strip_prefix(PREFIX)?).ok()
}

pub fn is_course(label: &str) -> bool {
    course_id(label).is_some()
}

fn configure_profile(
    _window: &Window,
    builder: WebviewBuilder<tauri::Wry>,
    id: Uuid,
) -> Result<WebviewBuilder<tauri::Wry>> {
    #[cfg(target_os = "macos")]
    let builder = builder.data_store_identifier(*id.as_bytes());

    #[cfg(not(target_os = "macos"))]
    let builder = builder.data_directory(
        _window
            .path()
            .app_local_data_dir()?
            .join("webviews")
            .join(id.to_string()),
    );

    Ok(builder)
}

fn create_webview(window: &Window, id: Uuid) -> Result<Webview> {
    let builder = WebviewBuilder::new(label(id), WebviewUrl::External(super::home_url()))
        .background_color((242, 244, 247).into())
        .devtools(true)
        .initialization_script(include_script!("webview-log.js"))
        .initialization_script_for_all_frames(include_script!("frame.js"))
        .on_navigation(|url| {
            log::debug!("检测到页面导航: {}", url);
            classify(url) != Type::Unknown
        })
        .on_page_load(move |view, payload| load_on(view, payload, id))
        .background_throttling(BackgroundThrottlingPolicy::Disabled);

    let builder = configure_profile(window, builder, id)?;
    let (position, size) = super::course_bounds(super::logical_size(window)?);
    Ok(window.add_child(builder, position, size)?)
}

async fn mount_webview(window: &Window, id: Uuid) -> Result<()> {
    let webview = create_webview(window, id)?;
    if let Err(error) = window.state::<Layers>().add(&webview, COURSE).await {
        webview
            .close()
            .context("新增标签页层级设置失败，回收 WebView 失败")?;
        return Err(error);
    }
    Ok(())
}

fn view(window: &Window, id: Uuid) -> Result<Webview> {
    window
        .get_webview(&label(id))
        .with_context(|| format!("未找到课程 WebView [{id}]"))
}

pub struct CourseViews {
    runtimes: Mutex<HashMap<Uuid, CourseRuntime>>,
    // Serialize native changes without holding the configuration lock across await.
    changes: tokio::sync::Mutex<()>,
}

impl CourseViews {
    fn from_tabs(tabs: &TabsConfig) -> Self {
        let runtimes = tabs
            .items
            .iter()
            .map(|tab| (tab.id, CourseRuntime::default()))
            .collect();
        Self {
            runtimes: Mutex::new(runtimes),
            changes: tokio::sync::Mutex::new(()),
        }
    }

    pub fn tabs(&self) -> CourseTabs {
        self.snapshot(&CONFIG.tabs.lock())
    }

    pub fn init(&self, window: &Window) -> Result<Vec<Webview>> {
        let ids = startup_order(&CONFIG.tabs.lock())?;
        ids.into_iter()
            .map(|id| {
                let webview = create_webview(window, id)?;
                webview.hide()?;
                Ok(webview)
            })
            .collect()
    }

    pub fn show(&self, window: &Window) -> Result<()> {
        let ids = startup_order(&CONFIG.tabs.lock())?;
        for id in ids {
            view(window, id)?.show()?;
        }
        Ok(())
    }

    pub fn is_active(&self, id: Uuid) -> bool {
        CONFIG.tabs.lock().active == id
    }

    pub fn active_view(&self, window: &Window) -> Result<Webview> {
        let id = CONFIG.tabs.lock().active;
        view(window, id)
    }

    pub fn rename(&self, id: Uuid, name: String) -> Result<()> {
        let mut tabs = CONFIG.tabs.lock();
        let i = index(&tabs, id)?;
        tabs.items[i].name = name;
        Ok(())
    }

    fn register(&self, tab: Tab) {
        let mut tabs = CONFIG.tabs.lock();
        self.set_active(&mut tabs, tab.id);
        tabs.items.push(tab);
    }

    pub async fn open(&self, window: &Window, tab: Tab) -> Result<()> {
        let _change = self.changes.lock().await;
        let id = tab.id;
        check_open(&CONFIG.tabs.lock(), id)?;
        // Register before add_child can fire its first page-load callback.
        self.runtimes.lock().insert(id, CourseRuntime::default());
        if let Err(error) = mount_webview(window, id).await {
            self.runtimes.lock().remove(&id);
            return Err(error);
        }
        self.register(tab);
        Ok(())
    }

    pub async fn select(&self, window: &Window, id: Uuid) -> Result<()> {
        let _change = self.changes.lock().await;
        index(&CONFIG.tabs.lock(), id)?;
        view(window, id)?.set_layer(COURSE).await?;
        self.set_active(&mut CONFIG.tabs.lock(), id);
        Ok(())
    }

    fn remove(&self, tabs: &mut TabsConfig, index: usize, next: Uuid) {
        let removed = tabs.items.remove(index);
        self.set_active(tabs, next);
        self.runtimes.lock().remove(&removed.id);
    }

    pub async fn close(&self, window: &Window, id: Uuid) -> Result<()> {
        let _change = self.changes.lock().await;
        let (index, next, active) = {
            let tabs = CONFIG.tabs.lock();
            let index = index(&tabs, id)?;
            (index, after_close(&tabs, index)?, tabs.active)
        };
        let webview = view(window, id)?;
        window
            .state::<Layers>()
            .close(&webview, (id == active).then(|| label(next)))
            .await?;
        self.remove(&mut CONFIG.tabs.lock(), index, next);
        Ok(())
    }
}

impl Default for CourseViews {
    fn default() -> Self {
        Self::from_tabs(&CONFIG.tabs.lock())
    }
}

#[cfg(test)]
#[path = "../../../tests/unit/app/course_views.rs"]
mod tests;
