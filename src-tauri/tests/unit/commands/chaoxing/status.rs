use super::*;
use serde_json::{json, to_value};

#[test]
fn course_status_uses_tagged_payloads() {
    for (status, kind) in [
        (CourseStatus::Waiting(()), "waiting"),
        (CourseStatus::Start(()), "start"),
        (CourseStatus::Cancel(()), "cancel"),
        (CourseStatus::Finish(()), "finish"),
    ] {
        let expected = json!({"kind": kind, "payload": null});
        assert_eq!(to_value(&status).unwrap(), expected);
        let decoded: CourseStatus = serde_json::from_value(expected).unwrap();
        assert_eq!(
            std::mem::discriminant(&decoded),
            std::mem::discriminant(&status)
        );
    }

    let task = json!({"kind": "task", "payload": {"index": 1, "category": "Video"}});
    let decoded: CourseStatus = serde_json::from_value(task.clone()).unwrap();
    assert!(matches!(
        &decoded,
        CourseStatus::Task(TaskProgressPayload { index: 1, category }) if category == "Video"
    ));
    assert_eq!(to_value(decoded).unwrap(), task);

    let chapter = CourseStatus::Chapter(ChapterProgressPayload {
        title: "第一章".into(),
        index: 2,
        completed: 1,
        total: 10,
    });
    assert_eq!(
        to_value(chapter).unwrap(),
        json!({"kind": "chapter", "payload": {"title": "第一章", "index": 2, "completed": 1, "total": 10}})
    );
    let tab = CourseStatus::Tab(TabProgressPayload { total: 3, index: 1 });
    assert_eq!(
        to_value(tab).unwrap(),
        json!({"kind": "tab", "payload": {"total": 3, "index": 1}})
    );
}
