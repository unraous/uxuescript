use crate::core::script::include_script;
use anyhow::anyhow;
use tauri::utils::config::BackgroundThrottlingPolicy;
use tauri::{LogicalPosition, LogicalSize, Url, Webview, WebviewBuilder, WebviewUrl};

mod course_mask;
pub mod course_views;
pub mod layer;

fn select_home_url(old_home: bool) -> Url {
    let url = if old_home {
        "https://i.mooc.chaoxing.com/"
    } else {
        "https://i.chaoxing.com/"
    };
    url.parse().expect("主页 URL 无效")
}

pub fn home_url() -> Url {
    select_home_url(crate::config::CONFIG.general.lock().old_home)
}

pub fn course_bounds(size: LogicalSize<f64>) -> (LogicalPosition<f64>, LogicalSize<f64>) {
    (
        LogicalPosition::new(size.width * 0.51, size.height * 0.46),
        LogicalSize::new(size.width * 0.48, size.height * 0.48),
    )
}

pub fn logical_size(window: &tauri::Window) -> tauri::Result<LogicalSize<f64>> {
    Ok(window.inner_size()?.to_logical(window.scale_factor()?))
}

pub fn init_on(window: &tauri::Window, label: &str) -> Result<Webview, Box<dyn std::error::Error>> {
    log::debug!("开始初始化Webview [{}]", label);
    let logical_size = logical_size(window)?;

    let (builder, position, size) = match label {
        "main" => (
            WebviewBuilder::new(label, WebviewUrl::App("main.html".into()))
                .background_color((0, 0, 0, 0).into())
                .devtools(cfg!(debug_assertions)),
            LogicalPosition::new(0.0, 0.0),
            logical_size,
        ),
        "mask" => (
            WebviewBuilder::new(label, WebviewUrl::App("mask.html".into()))
                .background_color((0, 0, 0, 0).into())
                .devtools(true),
            LogicalPosition::new(0.0, 0.0),
            logical_size,
        ),
        "chaoxing-mask" => {
            let (position, size) = course_bounds(logical_size);
            (
                WebviewBuilder::new(label, WebviewUrl::App("mask.chaoxing.html".into()))
                    .background_color((0, 0, 0, 0).into())
                    .devtools(true)
                    .initialization_script(include_script!("webview-log.js")),
                position,
                size,
            )
        }
        _ => return Err(anyhow!("未知的Webview标签").into()),
    };

    log::debug!(
        "Webview [{}] 初始化参数 - 位置: ({}, {}), 大小: ({}x{})",
        label,
        position.x,
        position.y,
        size.width,
        size.height
    );
    Ok(window.add_child(
        builder.background_throttling(BackgroundThrottlingPolicy::Disabled),
        position,
        size,
    )?)
}

#[cfg(test)]
#[path = "../../tests/unit/app/webview.rs"]
mod tests;
