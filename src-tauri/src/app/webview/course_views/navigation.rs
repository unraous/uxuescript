use super::{CourseViews, view};
use crate::config::CONFIG;
use anyhow::{Context, Result};

use tauri::{Url, Window};
use uuid::Uuid;

#[derive(Clone, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct NavigationState {
    pub url: Option<String>,
    pub can_go_back: bool,
    pub can_go_forward: bool,
}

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

    fn can_back(&self) -> bool {
        self.index > 0
    }

    fn can_forward(&self) -> bool {
        self.index + 1 < self.urls.len()
    }

    pub(super) fn snapshot(&self) -> NavigationState {
        NavigationState {
            url: self.urls.get(self.index).map(ToString::to_string),
            can_go_back: self.can_back(),
            can_go_forward: self.can_forward(),
        }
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
    pub(crate) fn record(&self, id: Uuid, url: Url) -> Option<NavigationState> {
        // A page load can finish after the tab has closed.
        let mut runtimes = self.runtimes.lock();
        let runtime = runtimes.get_mut(&id)?;
        runtime.history.push(url);
        runtime.progress = Default::default();
        Some(runtime.history.snapshot())
    }

    // Capture the target with its history, then release both locks before native navigation.
    pub fn back(&self, window: &Window) -> Result<()> {
        let (id, url) = {
            let tabs = CONFIG.tabs.lock();
            let mut runtime = self.runtime(tabs.active)?;
            runtime.task.clear();
            (
                tabs.active,
                runtime
                    .history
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
            let mut runtime = self.runtime(tabs.active)?;
            runtime.task.clear();
            (
                tabs.active,
                runtime
                    .history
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
