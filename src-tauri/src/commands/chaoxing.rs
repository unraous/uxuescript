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
    let started = std::time::Instant::now();
    quiz::check_model()
        .await
        .inspect_err(|_| {
            log::warn!(
                "模型连接测试失败，耗时 {} ms",
                started.elapsed().as_millis()
            )
        })
        .map_err(|error| anyhow::anyhow!("{error:#}"))?;
    log::info!(
        "模型连接测试成功，耗时 {} ms",
        started.elapsed().as_millis()
    );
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
    let started = std::time::Instant::now();
    match quiz::solve(payload, allow_partial).await {
        Ok(answers) => {
            log::info!(
                "求解返回 {} 条答案，耗时 {} ms",
                answers.len(),
                started.elapsed().as_millis()
            );
            Ok(answers)
        }
        Err(e) => {
            log::error!("求解失败，耗时 {} ms: {e:#}", started.elapsed().as_millis());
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
    let resume = views.webview_runtime(&webview)?.task.resume_course();
    if resume {
        log::debug!("[{}] 已恢复上次课程任务", webview.label());
    }
    Ok(resume)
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
    match &status {
        CourseStatus::Waiting(_) => log::trace!("[tabs] [{id}] 等待课程开始"),
        CourseStatus::Start(_) => log::info!("[tabs] [{id}] 课程任务开始"),
        CourseStatus::Chapter(p) => log::debug!(
            "[tabs] [{id}] 章节索引 {}，已完成 {}/{}",
            p.index,
            p.completed,
            p.total
        ),
        CourseStatus::Tab(p) => {
            log::trace!("[tabs] [{id}] 章节页索引 {}，共 {} 页", p.index, p.total)
        }
        CourseStatus::Task(p) => log::trace!("[tabs] [{id}] 任务点索引 {}", p.index),
        CourseStatus::Cancel(_) => log::info!("[tabs] [{id}] 课程任务取消"),
        CourseStatus::Finish(_) => log::info!("[tabs] [{id}] 课程任务完成"),
    }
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
