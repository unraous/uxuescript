use super::{CourseViews, course_id, navigation::UrlStack};
use crate::commands::{
    chaoxing::{CourseMetaMap, CourseProgress},
    task::TaskSession,
};
use crate::config::tabs::TabsConfig;
use anyhow::{Context, Result};
use parking_lot::{MappedMutexGuard, MutexGuard};
use tauri::Webview;
use tokio::sync::watch;
use uuid::Uuid;

#[derive(Default)]
pub(crate) struct CourseRuntime {
    pub history: UrlStack,
    pub task: TaskSession,
    pub metadata: CourseMetaMap,
    pub progress: CourseProgress,
    // Replacing the document or closing the tab drops its pending prompt.
    prompt: Option<watch::Sender<()>>,
}

impl CourseViews {
    pub(crate) fn runtime(&self, id: Uuid) -> Result<MappedMutexGuard<'_, CourseRuntime>> {
        MutexGuard::try_map(self.runtimes.lock(), |all| all.get_mut(&id))
            .map_err(|_| anyhow::anyhow!("标签页 [{id}] 已关闭"))
    }

    pub(crate) fn webview_runtime(
        &self,
        webview: &Webview,
    ) -> Result<MappedMutexGuard<'_, CourseRuntime>> {
        let id = course_id(webview.label()).context("请求来源不是课程标签")?;
        self.runtime(id)
    }

    pub(crate) fn cancel_prompt(&self, id: Uuid) {
        if let Some(runtime) = self.runtimes.lock().get_mut(&id) {
            runtime.prompt = None;
        }
    }

    pub(crate) fn register_prompt(&self, id: Uuid) -> Result<Option<watch::Receiver<()>>> {
        let mut runtime = self.runtime(id)?;
        if runtime.prompt.as_ref().is_some_and(|tx| !tx.is_closed()) {
            return Ok(None);
        }
        let (tx, rx) = watch::channel(());
        runtime.prompt = Some(tx);
        Ok(Some(rx))
    }

    pub(super) fn set_active(&self, tabs: &mut TabsConfig, id: Uuid) {
        let previous = std::mem::replace(&mut tabs.active, id);
        if previous != id {
            let all = self.runtimes.lock();
            for key in [previous, id] {
                if let Some(tx) = &all[&key].prompt {
                    tx.send_replace(());
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "../../../../tests/unit/app/course_views/runtime.rs"]
mod tests;
