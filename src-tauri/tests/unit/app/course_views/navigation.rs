use super::*;
use crate::config::tabs::{Tab, TabsConfig};

fn url(value: &str) -> Url {
    value.parse().expect("test URL should be valid")
}

#[test]
fn ignores_blank_and_duplicate_current_urls() {
    let mut stack = UrlStack::default();

    stack.push(url("about:blank"));
    assert_eq!(stack.current(), None);

    let home = url("https://example.com/home");
    stack.push(home.clone());
    stack.push(home.clone());

    assert_eq!(stack.current(), Some(home));
    assert!(!stack.can_back());
    assert!(!stack.can_forward());
}

#[test]
fn navigates_back_and_forward_without_leaving_history_bounds() {
    let mut stack = UrlStack::default();
    let home = url("https://example.com/home");
    let course = url("https://example.com/course");
    let task = url("https://example.com/task");

    stack.push(home.clone());
    stack.push(course.clone());
    stack.push(task.clone());

    assert!(stack.can_back());
    assert_eq!(stack.back(), Some(course.clone()));
    assert_eq!(stack.back(), Some(home.clone()));
    assert_eq!(stack.back(), None);
    assert_eq!(stack.current(), Some(home));

    assert_eq!(stack.forward(), Some(course));
    assert_eq!(stack.forward(), Some(task));
    assert_eq!(stack.forward(), None);
}

#[test]
fn pushing_after_back_discards_forward_history() {
    let mut stack = UrlStack::default();
    let home = url("https://example.com/home");
    let course = url("https://example.com/course");
    let task = url("https://example.com/task");

    stack.push(home.clone());
    stack.push(course.clone());
    stack.push(url("https://example.com/old-task"));
    assert_eq!(stack.back(), Some(course.clone()));

    stack.push(task.clone());

    assert_eq!(stack.current(), Some(task));
    assert!(!stack.can_forward());
    assert_eq!(stack.back(), Some(course));
    assert_eq!(stack.back(), Some(home));
}

#[test]
fn history_follows_the_source_view_and_is_removed_on_close() {
    let mut tabs = TabsConfig::default();
    let first = tabs.active;
    let second = Uuid::new_v4();
    tabs.items.push(Tab {
        id: second,
        name: "课程".into(),
    });
    tabs.active = second;
    let views = CourseViews::from_tabs(&tabs);
    let home: Url = "https://example.com/home".parse().unwrap();
    let course: Url = "https://example.com/course".parse().unwrap();
    let task: Url = "https://example.com/task".parse().unwrap();
    views.record(first, home.clone());
    let pushed = views.record(second, task.clone()).unwrap();
    assert_eq!(pushed.url, Some(task.to_string()));
    assert!(!pushed.can_go_back && !pushed.can_go_forward);
    views.record(first, course.clone());
    assert_eq!(
        views.runtime(second).unwrap().history.current(),
        Some(task.clone())
    );
    assert_eq!(views.runtime(tabs.active).unwrap().history.back(), None);
    assert_eq!(views.snapshot(&tabs).navigation.url, pushed.url);
    tabs.active = first;
    let selected = views.snapshot(&tabs).navigation;
    assert_eq!(selected.url, Some(course.to_string()));
    assert!(selected.can_go_back && !selected.can_go_forward);
    assert_eq!(
        views.runtime(tabs.active).unwrap().history.back(),
        Some(home)
    );
    views.remove(&mut tabs, 1, first);
    assert!(views.record(second, task).is_none());
    assert!(views.snapshot(&tabs).navigation.can_go_forward);
    assert!(!views.runtimes.lock().contains_key(&second));
    assert_eq!(
        views.runtime(first).unwrap().history.forward(),
        Some(course)
    );
}
