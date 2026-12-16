use super::*;
use crate::commands::chaoxing::{CourseMetadata, CourseStatus};
use crate::config::tabs::Tab;

fn pair() -> (CourseViews, TabsConfig, Uuid, Uuid) {
    let mut tabs = TabsConfig::default();
    let first = tabs.active;
    let second = Uuid::new_v4();
    tabs.items.push(Tab {
        id: second,
        name: "课程".into(),
    });
    (CourseViews::from_tabs(&tabs), tabs, first, second)
}

#[test]
fn same_course_has_separate_metadata_and_progress_in_each_view() {
    let (views, mut tabs, first, second) = pair();
    for (id, name) in [(first, "A"), (second, "B")] {
        views.record(id, "https://example.com/?courseId=42".parse().unwrap());
        let mut runtime = views.runtime(id).unwrap();
        runtime.metadata.insert(
            "42".into(),
            CourseMetadata {
                title: name.into(),
                cover: String::new(),
            },
        );
        runtime.apply_status(CourseStatus::Start(()));
    }
    views.set_active(&mut tabs, second);
    views
        .runtime(first)
        .unwrap()
        .apply_status(CourseStatus::Finish(()));
    let current = views.runtime(tabs.active).unwrap().progress.clone();
    assert_eq!(current.metadata.title, "B");
    assert_eq!(serde_json::to_value(current).unwrap()["state"], "executing");
    views.set_active(&mut tabs, first);
    views.remove(&mut tabs, 1);
    assert!(views.runtime(second).is_err());
    let restored = views.runtime(tabs.active).unwrap().progress.clone();
    assert_eq!(restored.metadata.title, "A");
    assert_eq!(serde_json::to_value(restored).unwrap()["state"], "finished");
}

#[test]
fn confirmations_follow_selection_and_expire_on_navigation_or_close() {
    let (views, mut tabs, first, second) = pair();
    let mut a = views.register_prompt(first).unwrap().unwrap();
    let mut b = views.register_prompt(second).unwrap().unwrap();
    assert!(views.register_prompt(first).unwrap().is_none());
    views.set_active(&mut tabs, second);
    assert!(a.has_changed().unwrap());
    assert!(b.has_changed().unwrap());
    a.borrow_and_update();
    b.borrow_and_update();
    views.cancel_prompt(first);
    assert!(a.has_changed().is_err());
    assert!(!b.has_changed().unwrap());
    let fresh = views.register_prompt(first).unwrap().unwrap();
    views.set_active(&mut tabs, first);
    views.remove(&mut tabs, 1);
    assert!(b.has_changed().is_err());
    assert!(fresh.has_changed().unwrap());
}
