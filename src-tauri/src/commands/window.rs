use tauri::window::Window;
/// 发起窗口关闭请求；保存配置与退场动画由窗口事件监听器处理。
#[uxs_commands::command]
pub fn close(window: Window) {
    if let Err(error) = window.close() {
        log::error!("请求关闭主窗口失败: {error}");
    }
}

/// macOS 隐藏整个应用以保留独立全屏空间，其他平台最小化窗口。
#[uxs_commands::command]
pub fn minimize(window: Window) {
    #[cfg(target_os = "macos")]
    if let Err(error) = tauri::Manager::app_handle(&window).hide() {
        log::error!("隐藏应用失败: {error}");
    }
    #[cfg(not(target_os = "macos"))]
    if let Err(error) = window.minimize() {
        log::error!("最小化主窗口失败: {error}");
    }
}
