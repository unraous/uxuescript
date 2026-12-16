use anyhow::{Context, Result};
use parking_lot::Mutex;
use std::time::Duration;
use tauri::{Emitter, Listener, Manager, Webview, Window};
use tokio::sync::oneshot;
use uuid::Uuid;

const LABEL: &str = "chaoxing-mask";

// A confirmation can disappear or resume underneath a running tab transition.
#[derive(Default)]
pub(super) struct CourseMask(Mutex<usize>);

pub(crate) struct VisibleMask<'a> {
    pub view: Webview,
    owners: &'a Mutex<usize>,
}

impl CourseMask {
    pub(super) fn show(&self, window: &Window) -> Result<VisibleMask<'_>> {
        let view = window.get_webview(LABEL).context("未找到课程遮罩")?;
        let mut owners = self.0.lock();
        if *owners == 0 {
            view.show()?;
        }
        *owners += 1;
        Ok(VisibleMask {
            view,
            owners: &self.0,
        })
    }
}

impl Drop for VisibleMask<'_> {
    fn drop(&mut self) {
        let mut owners = self.owners.lock();
        *owners -= 1;
        if *owners == 0 {
            if let Err(error) = self.view.hide() {
                log::error!("隐藏课程遮罩失败: {error}");
            }
        }
    }
}

impl VisibleMask<'_> {
    async fn animate(&self, phase: &str) -> Result<()> {
        let reply = format!("tab-transition-{}", Uuid::new_v4());
        let (tx, rx) = oneshot::channel();
        let listener = self.view.once(reply.clone(), move |_| {
            let _ = tx.send(());
        });
        let result = async {
            self.view.emit_to(LABEL, "tab-transition", (phase, reply))?;
            tokio::time::timeout(Duration::from_secs(2), rx)
                .await
                .context("课程遮罩动画超时")??;
            Ok(())
        }
        .await;
        self.view.unlisten(listener);
        result
    }

    pub(super) async fn play(&self, phase: &str) -> Result<()> {
        let result = self.animate(phase).await;
        if result.is_err() {
            if let Err(error) = self.view.emit_to(LABEL, "tab-transition", ("reset", "")) {
                log::error!("重置课程遮罩失败: {error}");
            }
        }
        result
    }
}
