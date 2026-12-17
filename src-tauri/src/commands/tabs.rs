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
    let id = Uuid::new_v4();
    views
        .open(&window, Tab { id, name })
        .await
        .inspect_err(|error| log::error!("新建账号 [{id}] 失败：{error:#}"))?;
    let tabs = views.tabs();
    log::info!("已新建账号 [{id}]，当前共 {} 个账号", tabs.items.len());
    Ok(tabs)
}

#[uxs_commands::command]
pub async fn select_tab(
    window: Window,
    views: State<'_, CourseViews>,
    id: Uuid,
) -> CommandsResult<CourseTabs> {
    views
        .select(&window, id)
        .await
        .inspect_err(|error| log::error!("切换至账号 [{id}] 失败：{error:#}"))?;
    Ok(views.tabs())
}

#[uxs_commands::command]
pub async fn close_tab(
    window: Window,
    views: State<'_, CourseViews>,
    id: Uuid,
) -> CommandsResult<CourseTabs> {
    views
        .close(&window, id)
        .await
        .inspect_err(|error| log::error!("关闭账号 [{id}] 失败：{error:#}"))?;
    let tabs = views.tabs();
    log::info!(
        "已关闭账号 [{id}]，剩余 {} 个账号，当前选中账号 [{}]",
        tabs.items.len(),
        tabs.active
    );
    Ok(tabs)
}

#[uxs_commands::command]
pub fn rename_tab(views: State<CourseViews>, id: Uuid, name: String) -> CommandsResult<CourseTabs> {
    views.rename(id, name).inspect_err(|error| {
        log::error!("重命名账号 [{id}] 失败：{error}");
    })?;
    log::info!("已更新账号 [{id}] 的标签名称");
    Ok(views.tabs())
}
