use super::CommandsResult;
use crate::app::webview::course_views::{CourseViews, course_id};
use crate::config::CONFIG;

use anyhow::anyhow;
use serde::Serialize;
use specta::Type;
use tauri::{Emitter, Listener, Manager, State, Webview, window::Window};
use tokio::sync::{Mutex, oneshot};

#[derive(Default)]
pub struct Confirmations(Mutex<()>, Mutex<()>);

#[derive(Clone, serde::Deserialize, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ConfirmOptions {
    pub title: Option<String>,
    pub read_seconds: Option<u32>,
    pub confirm_label: Option<String>,
    pub cancel_label: Option<String>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct Confirmation {
    message: String,
    options: Option<ConfirmOptions>,
}

fn confirmation(
    message: String,
    mut options: Option<ConfirmOptions>,
    skip_countdown: bool,
) -> Confirmation {
    if skip_countdown && let Some(options) = &mut options {
        options.read_seconds = None;
    }
    Confirmation { message, options }
}

async fn show_confirmation(
    mask: &Webview,
    prompt: &Confirmation,
    page: Option<&mut tokio::sync::watch::Receiver<()>>,
) -> CommandsResult<Option<bool>> {
    let mask_label = mask.label();
    let (sender, receiver) = oneshot::channel();
    let listener = mask.once("confirmation-result", move |event| {
        let _ = sender.send(serde_json::from_str::<bool>(event.payload()));
    });

    if let Err(error) = mask.emit_to(mask_label, "confirmation-pop-up", prompt) {
        mask.unlisten(listener);
        return Err(error.into());
    }

    let mut receiver = receiver;
    let changed = async {
        match page {
            Some(page) => {
                let _ = page.changed().await;
            }
            None => std::future::pending().await,
        }
    };
    let (dismissed, result) = tokio::select! {
        result = &mut receiver => (false, result),
        _ = changed => {
            // Wait for the old mask to finish before another tab can reuse it.
            mask.emit_to(mask_label, "confirmation-dismissed", ())?;
            (true, receiver.await)
        }
    };
    let choice = result
        .map_err(|_| anyhow!("确认弹窗未能返回结果"))?
        .map_err(anyhow::Error::from)?;
    if dismissed {
        log::debug!("[{mask_label}] 页面或账号切换，收起确认弹窗");
    } else {
        log::debug!("[{mask_label}] 确认弹窗已响应");
    }
    Ok((!dismissed).then_some(choice))
}

/// 课程确认只在来源标签显示。切走时收起，切回时恢复，换页或关闭后结束。
#[uxs_commands::command(webview = "chaoxing")]
pub async fn confirm(
    webview: Webview,
    window: Window,
    state: State<'_, Confirmations>,
    views: State<'_, CourseViews>,
    message: String,
    options: Option<ConfirmOptions>,
) -> CommandsResult<bool> {
    let prompt = confirmation(message, options, CONFIG.general.lock().skip_countdown);
    if webview.label() == "main" {
        let Ok(_active) = state.0.try_lock() else {
            log::warn!("[mask] 已有主界面确认弹窗，本次请求返回取消");
            return Ok(false);
        };
        let mask = window
            .get_webview("mask")
            .ok_or_else(|| anyhow!("未找到主遮罩"))?;
        mask.show()?;
        let result = show_confirmation(&mask, &prompt, None).await;
        mask.hide()?;
        return Ok(result?.unwrap_or(false));
    }
    let id = course_id(webview.label()).ok_or_else(|| anyhow!("此 Webview 不能发起确认弹窗"))?;
    let Some(mut page) = views.register_prompt(id)? else {
        log::debug!("已忽略账号 [{id}] 的重复课程确认请求");
        return Ok(false);
    };
    loop {
        while !views.is_active(id) {
            if page.changed().await.is_err() {
                return Ok(false);
            }
        }
        let _active = state.1.lock().await;
        page.borrow_and_update();
        if page.has_changed().is_err() {
            return Ok(false);
        }
        if !views.is_active(id) {
            continue;
        }
        let mask = views.show_mask(&window)?;
        if let Some(choice) = show_confirmation(&mask.view, &prompt, Some(&mut page)).await? {
            return Ok(choice);
        }
    }
}

/// 显示初始化时隐藏的主界面和超星 Webview；此命令不检查页面加载状态。
#[uxs_commands::command(webview = "mask")]
pub fn show_content(window: Window) -> CommandsResult<()> {
    window
        .get_webview("main")
        .ok_or_else(|| anyhow!("未找到主界面 Webview"))?
        .show()?;
    window.state::<CourseViews>().show(&window)?;

    Ok(())
}

/// 异步隐藏遮罩，避免遮罩 Webview 等待自身 IPC 调用链；开屏完成时通知主界面。
#[uxs_commands::command(webview = "mask")]
pub fn hide_mask(window: Window, notify_startup: bool) -> CommandsResult<()> {
    let mask = window
        .get_webview("mask")
        .ok_or_else(|| anyhow!("未找到遮罩 Webview"))?;

    tauri::async_runtime::spawn(async move {
        let result = mask.hide().and_then(|_| {
            if notify_startup {
                window.emit_to("main", "startup-finished", ())
            } else {
                Ok(())
            }
        });
        if let Err(error) = result {
            log::error!("隐藏遮罩或发送开屏结束通知失败: {error}");
        } else if notify_startup {
            log::info!("开屏结束，已通知主界面");
        }
    });
    Ok(())
}

#[cfg(test)]
#[path = "../../tests/unit/commands/mask.rs"]
mod tests;
