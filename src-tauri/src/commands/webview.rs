/// 供主界面 [main] Webview 控制超星 [Chaoxing] Webview 的命令集。
use super::CommandsResult;

use crate::app::webview::{course_views::CourseViews, home_url};

use tauri::{Manager, window};

#[uxs_commands::command]
pub fn set_zoom(window: window::Window, scale: f64) -> CommandsResult<()> {
    super::course_webview(&window)?.set_zoom(scale)?;
    Ok(())
}

#[uxs_commands::command]
pub fn go_home(window: window::Window) -> CommandsResult<()> {
    let course = super::course_webview(&window)?;
    window
        .state::<CourseViews>()
        .webview_runtime(&course)?
        .task
        .clear();
    course.navigate(home_url())?;
    Ok(())
}

#[uxs_commands::command]
pub fn go_back(window: window::Window, views: tauri::State<CourseViews>) -> CommandsResult<()> {
    views.back(&window)?;
    Ok(())
}

#[uxs_commands::command]
pub fn go_forward(window: window::Window, views: tauri::State<CourseViews>) -> CommandsResult<()> {
    views.forward(&window)?;
    Ok(())
}

#[uxs_commands::command]
pub fn reload(window: window::Window) -> CommandsResult<()> {
    let course = super::course_webview(&window)?;
    window
        .state::<CourseViews>()
        .webview_runtime(&course)?
        .task
        .clear();
    course.reload()?;
    Ok(())
}
