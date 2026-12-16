use serde::{Deserialize, Serialize};
use specta::Type;
#[derive(Debug, Serialize, Deserialize, Type, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct ChapterProgressPayload {
    pub title: String,
    pub index: i32,
    pub completed: i32,
    pub total: i32,
}

#[derive(Debug, Serialize, Deserialize, Type, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct TabProgressPayload {
    pub total: i32,
    pub index: i32,
}

#[derive(Debug, Serialize, Deserialize, Type, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct TaskProgressPayload {
    pub index: i32,
    pub category: String,
}

#[derive(Debug, Serialize, Deserialize, Type, Clone)]
#[serde(rename_all = "camelCase", tag = "kind", content = "payload")]
pub enum CourseStatus {
    Waiting(()),
    Start(()),
    Chapter(ChapterProgressPayload),
    Tab(TabProgressPayload),
    Task(TaskProgressPayload),
    Cancel(()),
    Finish(()),
}

#[derive(Clone, Default, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum CoursePhase {
    #[default]
    Loading,
    Executing,
    Finished,
}

#[derive(Clone, Default, Serialize, Type)]
pub struct CourseProgress {
    pub state: CoursePhase,
    pub metadata: super::CourseMetadata,
    pub chapter: ChapterProgressPayload,
    pub tab: TabProgressPayload,
    pub task: TaskProgressPayload,
}

impl crate::app::webview::course_views::CourseRuntime {
    pub(crate) fn apply_status(&mut self, status: CourseStatus) {
        match status {
            CourseStatus::Waiting(()) => self.progress = CourseProgress::default(),
            CourseStatus::Start(()) => {
                self.task.start_course();
                let metadata = self.history.current().and_then(|url| {
                    let (_, id) = url.query_pairs().find(|(key, _)| key == "courseId")?;
                    self.metadata.get(&id)
                });
                self.progress = CourseProgress {
                    state: CoursePhase::Executing,
                    metadata: metadata.unwrap_or_default(),
                    ..Default::default()
                };
            }
            CourseStatus::Chapter(chapter) => self.progress.chapter = chapter,
            CourseStatus::Tab(tab) => self.progress.tab = tab,
            CourseStatus::Task(task) => self.progress.task = task,
            CourseStatus::Cancel(()) => {
                self.task.clear();
                self.progress = CourseProgress::default();
            }
            CourseStatus::Finish(()) => {
                self.task.clear();
                self.progress.state = CoursePhase::Finished;
            }
        }
    }
}

#[cfg(test)]
#[path = "../../../tests/unit/commands/chaoxing/status.rs"]
mod tests;
