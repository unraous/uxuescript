mod metadata;
mod status;

use crate::app::webview::course_views::{CourseViews, course_id};
use anyhow::Context;
pub use metadata::{CourseMetaMap, CourseMetadata};
pub use status::{CourseProgress, CourseStatus};
use tauri::{State, Webview};

use super::CommandsResult;

use crate::config::CONFIG;
use crate::core::quiz::{self, Folio, llm::AnswerItem};
use tauri::Emitter;

#[uxs_commands::command]
pub async fn load_course_cover(url: String) -> CommandsResult<String> {
    Ok(crate::core::image::download_data_url(&url).await?)
}

/// 用固定简答题检查当前 API 和模型，成功返回 ok，失败返回具体错误字符串。
#[uxs_commands::command]
pub async fn healthy() -> CommandsResult<String> {
    quiz::check_model()
        .await
        .map_err(|error| anyhow::anyhow!("{error:#}"))?;
    Ok("ok".to_owned())
}

#[cfg(test)]
#[path = "../../tests/unit/commands/chaoxing.rs"]
mod tests;

#[uxs_commands::command(webview = "chaoxing")]
pub async fn solve_questions(
    payload: Folio,
    allow_partial: bool,
) -> CommandsResult<Vec<AnswerItem>> {
    match quiz::solve(payload, allow_partial).await {
        Ok(answers) => {
            log::info!("solve_questions 答题成功，获得答案数量: {}", answers.len());
            Ok(answers)
        }
        Err(e) => {
            log::error!("solve_questions 答题失败，详细原因: {:?}", e);
            Err(e.into())
        }
    }
}

#[uxs_commands::command(webview = "chaoxing")]
pub fn insert_course_meta_map(
    webview: Webview,
    views: State<CourseViews>,
    course_id: String,
    metadata: CourseMetadata,
) -> CommandsResult<()> {
    views
        .webview_runtime(&webview)?
        .metadata
        .insert(course_id, metadata);
    Ok(())
}

#[uxs_commands::command(webview = "chaoxing")]
pub fn query_course_meta(
    webview: Webview,
    views: State<CourseViews>,
    course_id: String,
) -> CommandsResult<Option<CourseMetadata>> {
    Ok(views.webview_runtime(&webview)?.metadata.get(&course_id))
}

#[uxs_commands::command(webview = "chaoxing")]
pub fn course_automation(webview: Webview, views: State<CourseViews>) -> CommandsResult<bool> {
    Ok(views.webview_runtime(&webview)?.task.resume_course())
}

#[uxs_commands::command]
pub fn course_progress(views: State<CourseViews>) -> CommandsResult<CourseProgress> {
    let tabs = CONFIG.tabs.lock();
    Ok(views.runtime(tabs.active)?.progress.clone())
}

#[uxs_commands::command(webview = "chaoxing")]
pub fn send_status(
    webview: Webview,
    views: State<CourseViews>,
    status: CourseStatus,
) -> CommandsResult<()> {
    let id = course_id(webview.label()).context("请求来源不是课程标签")?;
    log::debug!("接收到来自 [{id}] 的章节完成状态: {status:?}");
    views.runtime(id)?.apply_status(status);
    if views.is_active(id) {
        webview.emit_to("main", "status-update", ())?;
    }
    Ok(())
}

#[uxs_commands::command(webview = "chaoxing")]
pub fn platform() -> CommandsResult<String> {
    Ok(std::env::consts::OS.to_string())
}
