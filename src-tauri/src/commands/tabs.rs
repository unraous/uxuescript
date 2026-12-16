use super::CommandsResult;
use crate::app::webview::course_views::{CourseTabs, CourseViews};
use crate::config::tabs::Tab;
use tauri::{State, Window};
use uuid::Uuid;

#[uxs_commands::command]
pub fn course_tabs(views: State<CourseViews>) -> CourseTabs {
    views.tabs()
}

#[uxs_commands::command]
pub async fn open_tab(
    window: Window,
    views: State<'_, CourseViews>,
    name: String,
) -> CommandsResult<CourseTabs> {
    views
        .open(
            &window,
            Tab {
                id: Uuid::new_v4(),
                name,
            },
        )
        .await?;
    Ok(views.tabs())
}

#[uxs_commands::command]
pub async fn select_tab(
    window: Window,
    views: State<'_, CourseViews>,
    id: Uuid,
) -> CommandsResult<CourseTabs> {
    views.select(&window, id).await?;
    Ok(views.tabs())
}

#[uxs_commands::command]
pub async fn close_tab(
    window: Window,
    views: State<'_, CourseViews>,
    id: Uuid,
) -> CommandsResult<CourseTabs> {
    views.close(&window, id).await?;
    Ok(views.tabs())
}

#[uxs_commands::command]
pub fn rename_tab(views: State<CourseViews>, id: Uuid, name: String) -> CommandsResult<CourseTabs> {
    views.rename(id, name).inspect_err(|error| {
        log::error!("[tabs] [{id}] 重命名失败: {error}");
    })?;
    log::info!("[tabs] [{id}] 标签名称已更新到内存配置");
    Ok(views.tabs())
}
