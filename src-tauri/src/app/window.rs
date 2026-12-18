use super::webview;

#[cfg(windows)]
mod fullscreen;
#[cfg(target_os = "macos")]
mod macos_titlebar;

use anyhow::Result;
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};
use tauri::{
    Emitter, Listener, LogicalPosition, LogicalSize, Manager, PhysicalSize, WindowBuilder,
    WindowEvent, image::Image, webview::Webview, window::Window,
};

#[derive(Clone, Copy, Debug)]
pub enum ExitReason {
    Close,
    Update,
}

async fn flush_app_state(window: &Window, reason: ExitReason) {
    let views = window.state::<webview::course_views::CourseViews>();
    if let Err(error) = views
        .save_on_exit(window, matches!(reason, ExitReason::Close))
        .await
    {
        log::error!("退出时保存配置或清理账号存储失败: {error:#}");
    }
}

/// 触发前端遮罩层退场动画与事件通知
async fn notify_exit_animation(window: &Window) {
    if let Some(mask) = window.get_webview("mask") {
        if let Err(error) = mask.show() {
            log::error!("显示退出遮罩失败: {error}");
        }
        if let Err(e) = mask.emit_to("mask", "close-event", &()) {
            log::error!("发送关闭动画事件失败: {}", e);
        }
    } else {
        log::error!("未找到遮罩Webview，无法执行关闭动画");
    }
}

/// Run the same exit animation and state flush before an updater exits the process directly.
pub async fn prepare_exit(window: &Window, reason: ExitReason) {
    let started = Instant::now();
    tokio::join!(
        tokio::time::sleep(Duration::from_millis(750)),
        notify_exit_animation(window),
        flush_app_state(window, reason),
    );
    log::info!(
        "退出收尾结束，原因 {reason:?}，耗时 {} ms",
        started.elapsed().as_millis()
    );
}

async fn close(window: Window) {
    prepare_exit(&window, ExitReason::Close).await;
    if let Err(error) = window.destroy() {
        log::error!("销毁主窗口失败: {error}");
    }
}

fn resize(webview: &Webview, size: LogicalSize<f64>) -> Result<()> {
    let (pos, size) = if webview.label() == "chaoxing-mask"
        || webview::course_views::is_course(webview.label())
    {
        webview::course_bounds(size)
    } else {
        (LogicalPosition::new(0.0, 0.0), size)
    };
    webview.set_position(pos)?;
    webview.set_size(size)?;
    Ok(())
}

fn resize_webviews(window: &Window, size: PhysicalSize<u32>) -> Result<()> {
    let size: LogicalSize<f64> = LogicalSize::from_physical(size, window.scale_factor()?);
    let webviews = window.webviews();
    for webview in webviews {
        resize(&webview, size)?;
    }
    Ok(())
}

/// 负责在接收到关闭请求时阻止默认销毁的窗口事件处理。
pub fn listener(window: &tauri::Window, event: &tauri::WindowEvent) {
    log::trace!("监听到窗口事件: {:?}", event);
    match event {
        WindowEvent::CloseRequested { api, .. } => {
            api.prevent_close();
            tauri::async_runtime::spawn(close(window.clone()));
        }
        WindowEvent::Destroyed => {
            window.state::<webview::layer::Layers>().remove(window);
        }
        WindowEvent::Resized(physical_size) => {
            if let Err(e) = resize_webviews(window, *physical_size) {
                log::error!("Resize时出现错误：{}", e);
            }
        }
        _ => {}
    }
}

/// 调试构建优先选取 1920×1080 显示器，否则使用枚举到的第一块显示器。
fn select_monitor_from(monitors: &[tauri::Monitor]) -> &tauri::Monitor {
    if cfg!(debug_assertions) {
        monitors
            .iter()
            .find(|m| {
                let size = m.size();
                size.width == 1920 && size.height == 1080
            })
            .unwrap_or(&monitors[0])
    } else {
        &monitors[0]
    }
}

/**
 * Creates a hidden fullscreen window and its child WebViews in order:
 * main, courses, chaoxing-mask, mask. Content is hidden initially;
 * the startup mask controls when the window and content become visible.
 *
 * Doesn't use `anyhow::Result` because `tauri::Builder::setup` strictly expects
 * `std::result::Result<(), Box<dyn std::error::Error>>` to prevent public API signature coupling with third-party error crates.
 */
pub fn init(app: &mut tauri::App) -> std::result::Result<(), Box<dyn std::error::Error>> {
    log::info!(
        "启动 uXueScript {}，平台 {}，日志级别 {}",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS,
        *crate::config::CONFIG.log_level.lock()
    );
    if let Some(warning) = &crate::config::CONFIG.load_warning {
        log::warn!("{warning}，本次使用默认配置，暂停保存和账号存储清理");
    }
    #[cfg(windows)]
    app.wry_plugin(fullscreen::Fullscreen);

    let monitors = app.available_monitors()?;

    let target_monitor = select_monitor_from(&monitors);
    let monitor_pos = target_monitor.position();

    let builder = WindowBuilder::new(app, "app")
        .title("uxuescript")
        .fullscreen(true)
        .visible(false)
        .position(monitor_pos.x as f64, monitor_pos.y as f64)
        .background_color((0, 0, 0).into())
        .icon(Image::from_bytes(include_bytes!("../../icons/icon.ico"))?)?;
    #[cfg(target_os = "macos")]
    let window = macos_titlebar::build(builder)?;
    #[cfg(not(target_os = "macos"))]
    let window = builder.build()?;

    webview::init_on(&window, "main")?.hide()?;
    let courses = window
        .state::<webview::course_views::CourseViews>()
        .init(&window)?;
    webview::init_on(&window, "chaoxing-mask")?.hide()?;
    let mask = webview::init_on(&window, "mask")?;
    let mut layers = vec![("main", 0)];
    layers.extend(
        courses
            .iter()
            .map(|course| (course.label(), webview::layer::COURSE)),
    );
    layers.extend([("chaoxing-mask", 2), ("mask", 3)]);
    window
        .state::<webview::layer::Layers>()
        .register(&window, &layers);
    let startup_started = Arc::new(AtomicBool::new(false));
    let startup_window = window.clone();
    mask.listen("mask-ready", move |_| {
        if startup_started.swap(true, Ordering::AcqRel) {
            return;
        }

        if let Err(error) = startup_window
            .show()
            .and_then(|_| startup_window.emit_to("mask", "start-event", ()))
        {
            startup_started.store(false, Ordering::Release);
            log::error!("启动开屏动画失败: {error}");
        }
    });

    Ok(())
}
