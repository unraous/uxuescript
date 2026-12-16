use tauri::window::Window;
/// 发起窗口关闭请求；保存配置与退场动画由窗口事件监听器处理。
#[uxs_commands::command]
pub fn close(window: Window) {
    if let Err(error) = window.close() {
        log::error!("请求关闭主窗口失败: {error}");
    }
}

/// 应用窗口最小化处理指令。
#[uxs_commands::command]
pub fn minimize(window: Window) {
    if let Err(error) = window.minimize() {
        log::error!("最小化主窗口失败: {error}");
    }
}
