mod navigation;
mod profiles;
mod runtime;
mod tabs;

use super::course_mask::{CourseMask, VisibleMask};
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
use std::{collections::HashMap, time::Instant};
pub use tabs::CourseTabs;
use tabs::{after_close, check_open, index, startup_order};
use tauri::{
    Emitter, Manager, Webview, WebviewBuilder, WebviewUrl, Window,
    utils::config::BackgroundThrottlingPolicy,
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

fn create_webview(window: &Window, id: Uuid, home: tauri::Url) -> Result<Webview> {
    let builder = WebviewBuilder::new(label(id), WebviewUrl::External(home))
        .background_color((242, 244, 247).into())
        .devtools(true)
        .initialization_script(include_script!("webview-log.js"))
        .initialization_script_for_all_frames(include_script!("frame.js"))
        .on_navigation(move |url| {
            let kind = classify(url);
            let allowed = kind != Type::Unknown;
            let action = if allowed { "放行" } else { "拦截" };
            log::debug!("账号 [{id}] {action}了 {kind:?} 页面的导航请求：{url}");
            allowed
        })
        .on_page_load(move |view, payload| load_on(view, payload, id))
        .background_throttling(BackgroundThrottlingPolicy::Disabled);

    let builder = profiles::configure(window, builder, id)?;
    let (position, size) = super::course_bounds(super::logical_size(window)?);
    let webview = window.add_child(builder, position, size)?;
    if let Err(error) = webview.hide() {
        webview
            .close()
            .context("隐藏新课程失败，回收 WebView 失败")?;
        return Err(error.into());
    }
    Ok(webview)
}

async fn mount_webview(window: &Window, id: Uuid, home: tauri::Url) -> Result<Webview> {
    let webview = create_webview(window, id, home)?;
    if let Err(error) = window.state::<Layers>().add(&webview, COURSE).await {
        webview
            .close()
            .context("新增标签页层级设置失败，回收 WebView 失败")?;
        return Err(error);
    }
    Ok(webview)
}

fn view(window: &Window, id: Uuid) -> Result<Webview> {
    window
        .get_webview(&label(id))
        .with_context(|| format!("未找到课程 WebView [{id}]"))
}

async fn transition<F: Future<Output = Result<()>>>(
    id: Uuid,
    play: impl Fn(&'static str) -> F,
    switch: impl Future<Output = Result<()>>,
) -> Result<()> {
    let started = Instant::now();
    play("cover").await.context("课程切换入场失败")?;
    let covered = Instant::now();
    let result = switch.await;
    let switched = Instant::now();
    // Always uncover. A failed exit cannot undo an already committed selection.
    if let Err(error) = play("reveal").await {
        log::warn!("切换至账号 [{id}] 时遮罩退场失败：{error:#}");
    }
    result?;
    let finished = Instant::now();
    log::debug!(
        "已切换至账号 [{id}]，耗时 {} ms",
        (finished - started).as_millis()
    );
    log::trace!(
        "账号 [{id}] 切换耗时明细：遮罩入场 {} ms，视图切换 {} ms，遮罩退场 {} ms",
        (covered - started).as_millis(),
        (switched - covered).as_millis(),
        (finished - switched).as_millis()
    );
    Ok(())
}

pub struct CourseViews {
    mask: CourseMask,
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
            mask: CourseMask::default(),
            runtimes: Mutex::new(runtimes),
            changes: tokio::sync::Mutex::new(()),
        }
    }

    pub fn tabs(&self) -> CourseTabs {
        self.snapshot(&CONFIG.tabs.lock())
    }

    pub fn init(&self, window: &Window) -> Result<Vec<Webview>> {
        let ids = startup_order(&CONFIG.tabs.lock())?;
        log::info!(
            "准备恢复 {} 个账号，当前选中账号 [{}]",
            ids.len(),
            CONFIG.tabs.lock().active
        );
        ids.into_iter()
            .map(|id| create_webview(window, id, super::home_url()))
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

    pub fn save_config(&self) -> Result<()> {
        let _change = self
            .changes
            .try_lock()
            .context("账号操作进行中，请稍后保存")?;
        CONFIG.save()
    }

    pub fn rename(&self, id: Uuid, name: String) -> Result<()> {
        let _change = self
            .changes
            .try_lock()
            .context("账号操作进行中，请稍后重命名")?;
        let mut tabs = CONFIG.tabs.lock();
        let i = index(&tabs, id)?;
        tabs.items[i].name = name;
        Ok(())
    }

    fn notify_tabs(&self, window: &Window) {
        if let Err(error) = window.emit_to("main", "course-tabs-changed", &self.tabs()) {
            log::warn!("推送课程标签状态失败: {error}");
        }
    }

    async fn stage(&self, window: &Window, id: Uuid, home: tauri::Url) -> Result<Webview> {
        // Register before add_child can fire its first page-load callback.
        self.runtimes.lock().insert(id, CourseRuntime::default());
        match mount_webview(window, id, home).await {
            Ok(target) => Ok(target),
            Err(error) => {
                self.runtimes.lock().remove(&id);
                Err(error)
            }
        }
    }

    async fn new_tab(&self, window: &Window, tab: Tab) -> Result<Webview> {
        let id = tab.id;
        check_open(&CONFIG.tabs.lock(), id)?;
        let target = self.stage(window, id, super::home_url()).await?;
        CONFIG.tabs.lock().items.push(tab);
        self.notify_tabs(window);
        Ok(target)
    }

    pub(crate) fn show_mask(&self, window: &Window) -> Result<VisibleMask<'_>> {
        self.mask.show(window)
    }

    async fn select_view(&self, window: &Window, id: Uuid, target: &Webview) -> Result<()> {
        let mask = self.show_mask(window)?;
        transition(id, |phase| mask.play(phase), async {
            target.set_layer(COURSE).await?;
            target.show()?;
            self.set_active(&mut CONFIG.tabs.lock(), id);
            self.notify_tabs(window);
            Ok(())
        })
        .await
    }

    pub async fn open(&self, window: &Window, tab: Tab) -> Result<()> {
        let _change = self.changes.lock().await;
        let id = tab.id;
        let target = self.new_tab(window, tab).await?;
        if let Err(error) = self.select_view(window, id, &target).await {
            // A failed first selection would leave a hidden tab as a close successor.
            window
                .state::<Layers>()
                .close(&target)
                .await
                .context("新标签激活失败，回收 WebView 失败")?;
            CONFIG.tabs.lock().items.retain(|tab| tab.id != id);
            self.runtimes.lock().remove(&id);
            self.notify_tabs(window);
            return Err(error);
        }
        Ok(())
    }

    pub async fn select(&self, window: &Window, id: Uuid) -> Result<()> {
        let _change = self.changes.lock().await;
        index(&CONFIG.tabs.lock(), id)?;
        if self.is_active(id) {
            return Ok(());
        }
        self.select_view(window, id, &view(window, id)?).await
    }

    fn remove(&self, tabs: &mut TabsConfig, index: usize) {
        let removed = tabs.items.remove(index);
        self.runtimes.lock().remove(&removed.id);
    }

    pub async fn close(&self, window: &Window, id: Uuid) -> Result<()> {
        let _change = self.changes.lock().await;
        let (index, next) = {
            let tabs = CONFIG.tabs.lock();
            let index = index(&tabs, id)?;
            (index, after_close(&tabs, index)?)
        };
        let webview = view(window, id)?;
        if self.is_active(id) {
            self.select_view(window, next, &view(window, next)?).await?;
        }
        window.state::<Layers>().close(&webview).await?;
        self.remove(&mut CONFIG.tabs.lock(), index);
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
