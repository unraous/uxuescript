use super::CommandsResult;
use crate::app::webview::course_views::CourseViews;
use crate::core::quiz::{Folio, llm::AnswerItem};
use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::{State, Url, Webview};

#[derive(Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ExamRun {
    pub phase: ExamPhase,
    pub index: u32,
    pub config: ExamConfig,
    pub entries: Vec<ExamEntry>,
    pub pages: Vec<Folio>,
    pub answers: Vec<AnswerItem>,
}

#[derive(Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum ExamPhase {
    Collect,
    Answer,
}

#[derive(Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ExamConfig {
    pub switching_cd: Option<f32>,
}

#[derive(Clone, Serialize, Deserialize, Type)]
pub struct ExamEntry {
    pub id: String,
    pub start: u32,
}

/// 跨页面保留本标签的任务状态，手动导航或任务结束后清除。
#[derive(Default)]
pub struct TaskSession {
    course_active: bool,
    return_trip: Option<(Url, Url)>,
    completed_task: Option<Url>,
    resume: bool,
    exam: Option<(String, ExamRun)>,
}

impl TaskSession {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn start_course(&mut self) {
        self.course_active = true;
    }

    pub fn resume_course(&mut self) -> bool {
        let resume = std::mem::take(&mut self.resume) && self.course_active;
        self.course_active = resume;
        if !resume {
            self.completed_task = None;
        }
        resume
    }
}

/// 在课程视图跳转到任务页面，并保存返回地址。
#[uxs_commands::command(webview = "chaoxing")]
pub fn navigate_to_task(
    webview: Webview,
    views: State<CourseViews>,
    url: String,
) -> CommandsResult<()> {
    let url = Url::parse(&url).map_err(anyhow::Error::from)?;
    if crate::core::url::classify(&url) == crate::core::url::Type::Unknown {
        return Err(anyhow::anyhow!("不支持的任务地址: {url}").into());
    }
    let return_url = webview.url()?;
    {
        let state = &mut views.webview_runtime(&webview)?.task;
        state.return_trip = Some((return_url, url.clone()));
        state.completed_task = None;
        state.resume = false;
        state.exam = None;
    }
    if let Err(error) = webview.navigate(url) {
        log::warn!("[{}] 跳转任务页失败，撤销返回记录", webview.label());
        views.webview_runtime(&webview)?.task.return_trip = None;
        return Err(error.into());
    }
    Ok(())
}

/// 任务完成后返回之前的页面，并发放一次性恢复凭证。
#[uxs_commands::command(webview = "chaoxing")]
pub fn return_from_task(webview: Webview, views: State<CourseViews>) -> CommandsResult<()> {
    let (url, task_url) = {
        let state = &mut views.webview_runtime(&webview)?.task;
        let (url, task_url) = state
            .return_trip
            .take()
            .ok_or_else(|| anyhow::anyhow!("当前没有需要返回的任务"))?;
        // 页面可能在命令返回前加载完成，先发放凭证；导航失败时撤销。
        state.resume = true;
        state.completed_task = Some(task_url.clone());
        (url, task_url)
    };
    if let Err(error) = webview.navigate(url.clone()) {
        let state = &mut views.webview_runtime(&webview)?.task;
        state.resume = false;
        state.completed_task = None;
        state.return_trip = Some((url, task_url));
        log::warn!("[{}] 返回课程失败，已恢复任务状态", webview.label());
        return Err(error.into());
    }
    Ok(())
}

/// 识别刚返回的任务，避免平台尚未更新完成标记时再次打开。
#[uxs_commands::command(webview = "chaoxing")]
pub fn take_completed_task(
    webview: Webview,
    views: State<CourseViews>,
    url: String,
) -> CommandsResult<bool> {
    let url = Url::parse(&url).map_err(anyhow::Error::from)?;
    let state = &mut views.webview_runtime(&webview)?.task;
    if state.completed_task.as_ref() == Some(&url) {
        state.completed_task = None;
        Ok(true)
    } else {
        Ok(false)
    }
}

/// 保存任务下一页面需要的状态。
#[uxs_commands::command(webview = "chaoxing")]
pub fn save_exam_state(
    webview: Webview,
    views: State<CourseViews>,
    key: String,
    value: ExamRun,
) -> CommandsResult<()> {
    views.webview_runtime(&webview)?.task.exam = Some((key, value));
    Ok(())
}

/// 读取本次任务的状态，供页面刷新后恢复。
#[uxs_commands::command(webview = "chaoxing")]
pub fn read_exam_state(
    webview: Webview,
    views: State<CourseViews>,
    key: String,
) -> CommandsResult<Option<ExamRun>> {
    Ok(views
        .webview_runtime(&webview)?
        .task
        .exam
        .as_ref()
        .filter(|(stored_key, _)| stored_key == &key)
        .map(|(_, value)| value.clone()))
}

/// 清除指定任务的状态。
#[uxs_commands::command(webview = "chaoxing")]
pub fn clear_exam_state(
    webview: Webview,
    views: State<CourseViews>,
    key: String,
) -> CommandsResult<()> {
    let state = &mut views.webview_runtime(&webview)?.task;
    if state
        .exam
        .as_ref()
        .is_some_and(|(stored_key, _)| stored_key == &key)
    {
        state.exam = None;
    }
    Ok(())
}

#[cfg(test)]
#[path = "../../tests/unit/commands/task.rs"]
mod tests;
