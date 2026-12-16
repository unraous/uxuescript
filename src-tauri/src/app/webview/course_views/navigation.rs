use super::{CourseViews, view};
use crate::config::{CONFIG, tabs::TabsConfig};
use anyhow::{Context, Result};
use parking_lot::{MappedMutexGuard, MutexGuard};
use tauri::{Url, Window};
use uuid::Uuid;

#[derive(Default)]
pub(crate) struct UrlStack {
    urls: Vec<Url>,
    index: usize,
}

impl UrlStack {
    pub(crate) fn current(&self) -> Option<Url> {
        self.urls.get(self.index).cloned()
    }

    fn push(&mut self, url: Url) {
        if url.as_str() == "about:blank" || self.urls.get(self.index) == Some(&url) {
            return;
        }
        self.urls.truncate(self.index + 1);
        self.index = self.urls.len();
        self.urls.push(url);
    }

    pub(crate) fn can_back(&self) -> bool {
        self.index > 0
    }

    pub(crate) fn can_forward(&self) -> bool {
        self.index + 1 < self.urls.len()
    }

    fn back(&mut self) -> Option<Url> {
        if !self.can_back() {
            return None;
        }
        self.index -= 1;
        self.current()
    }

    fn forward(&mut self) -> Option<Url> {
        if !self.can_forward() {
            return None;
        }
        self.index += 1;
        self.current()
    }
}

impl CourseViews {
    pub fn record(&self, id: Uuid, url: Url) {
        // A page load can finish after the tab has closed.
        if let Some(stack) = self.histories.lock().get_mut(&id) {
            stack.push(url);
        }
    }

    fn stack_for(&self, tabs: &TabsConfig) -> MappedMutexGuard<'_, UrlStack> {
        MutexGuard::map(self.histories.lock(), |histories| {
            histories
                .get_mut(&tabs.active)
                .expect("激活标签页缺少导航历史")
        })
    }

    pub(crate) fn active_stack(&self) -> MappedMutexGuard<'_, UrlStack> {
        self.stack_for(&CONFIG.tabs.lock())
    }

    // Capture the target with its history, then release both locks before native navigation.
    pub fn back(&self, window: &Window) -> Result<()> {
        let (id, url) = {
            let tabs = CONFIG.tabs.lock();
            (
                tabs.active,
                self.stack_for(&tabs)
                    .back()
                    .context("无法后退：没有更早的历史页面")?,
            )
        };
        view(window, id)?.navigate(url)?;
        Ok(())
    }

    pub fn forward(&self, window: &Window) -> Result<()> {
        let (id, url) = {
            let tabs = CONFIG.tabs.lock();
            (
                tabs.active,
                self.stack_for(&tabs)
                    .forward()
                    .context("无法前进：没有更新的历史页面")?,
            )
        };
        view(window, id)?.navigate(url)?;
        Ok(())
    }
}

#[cfg(test)]
#[path = "../../../../tests/unit/app/course_views/navigation.rs"]
mod tests;
