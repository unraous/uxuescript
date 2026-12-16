use super::*;
use crate::config::tabs::Tab;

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
    views.record(second, task.clone());
    views.record(first, course.clone());
    assert_eq!(views.stack_for(&tabs).current(), Some(task.clone()));
    assert_eq!(views.stack_for(&tabs).back(), None);
    tabs.active = first;
    assert_eq!(views.stack_for(&tabs).back(), Some(home));
    views.remove(&mut tabs, 1, first);
    views.record(second, task);
    assert!(!views.histories.lock().contains_key(&second));
    assert_eq!(views.stack_for(&tabs).forward(), Some(course));
}
