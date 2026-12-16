/// 供主界面 [main] Webview 控制超星 [Chaoxing] Webview 的命令集。
use super::CommandsResult;

use crate::app::webview::{course_views::CourseViews, home_url};

use tauri::{Manager, window};

fn stop_task(window: &window::Window) {
    window.state::<super::task::TaskSession>().clear();
}

#[uxs_commands::command]
pub fn set_zoom(window: window::Window, scale: f64) -> CommandsResult<()> {
    super::course_webview(&window)?.set_zoom(scale)?;
    Ok(())
}

#[uxs_commands::command]
pub fn can_go_back(views: tauri::State<CourseViews>) -> bool {
    views.active_stack().can_back()
}

#[uxs_commands::command]
pub fn can_go_forward(views: tauri::State<CourseViews>) -> bool {
    views.active_stack().can_forward()
}

#[uxs_commands::command]
pub fn go_home(window: window::Window) -> CommandsResult<()> {
    stop_task(&window);
    super::course_webview(&window)?.navigate(home_url())?;
    Ok(())
}

#[uxs_commands::command]
pub fn go_back(window: window::Window, views: tauri::State<CourseViews>) -> CommandsResult<()> {
    stop_task(&window);
    views.back(&window)?;
    Ok(())
}

#[uxs_commands::command]
pub fn go_forward(window: window::Window, views: tauri::State<CourseViews>) -> CommandsResult<()> {
    stop_task(&window);
    views.forward(&window)?;
    Ok(())
}

#[uxs_commands::command]
pub fn current_url(views: tauri::State<CourseViews>) -> Option<String> {
    views.active_stack().current().map(|url| url.to_string())
}

#[uxs_commands::command]
pub fn reload(window: window::Window) -> CommandsResult<()> {
    stop_task(&window);
    super::course_webview(&window)?.reload()?;
    Ok(())
}
