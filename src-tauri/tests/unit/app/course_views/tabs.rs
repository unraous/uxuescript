use super::*;
use crate::config::tabs::Tab;

fn add(tabs: &mut TabsConfig) -> Uuid {
    let id = Uuid::new_v4();
    check_open(tabs, id).unwrap();
    tabs.items.push(Tab {
        id,
        name: "课程".into(),
    });
    tabs.active = id;
    id
}

#[test]
fn closing_prefers_right_then_left_and_preserves_unrelated_selection() {
    let mut tabs = TabsConfig::default();
    assert!(after_close(&tabs, 0).is_err());
    let middle = add(&mut tabs);
    let last = add(&mut tabs);
    assert_eq!(after_close(&tabs, 0).unwrap(), last);
    assert_eq!(after_close(&tabs, 2).unwrap(), middle);
    tabs.active = middle;
    assert_eq!(after_close(&tabs, 1).unwrap(), last);
}

#[test]
fn restores_active_view_last_without_moving_the_tab() {
    let mut tabs = TabsConfig::default();
    let first = tabs.active;
    let middle = add(&mut tabs);
    let last = add(&mut tabs);
    tabs.active = middle;
    let original = tabs.clone();
    assert_eq!(startup_order(&tabs).unwrap(), [first, last, middle]);
    assert_eq!(tabs, original);
}

#[test]
fn limits_new_tabs_without_blocking_restore() {
    let mut tabs = TabsConfig::default();
    assert!(CourseTabs::from(&tabs).can_open);
    for _ in 1..LIMIT {
        add(&mut tabs);
    }
    assert!(!CourseTabs::from(&tabs).can_open);
    assert!(check_open(&tabs, Uuid::new_v4()).is_err());
    tabs.items.push(Tab {
        id: Uuid::new_v4(),
        name: "已保存的课程".into(),
    });
    let ids = startup_order(&tabs).unwrap();
    assert_eq!(ids.len(), LIMIT + 1);
    assert_eq!(ids.last(), Some(&tabs.active));
    assert!(check_open(&tabs, Uuid::new_v4()).is_err());
}

#[test]
fn rejects_invalid_tab_sets() {
    let mut tabs = TabsConfig::default();
    assert!(check_open(&tabs, tabs.active).is_err());
    add(&mut tabs);
    tabs.items[0].id = tabs.active;
    assert!(startup_order(&tabs).is_err());
    tabs.items.remove(0);
    tabs.active = Uuid::new_v4();
    assert!(startup_order(&tabs).is_err());
    tabs.items.clear();
    assert!(startup_order(&tabs).is_err());
}
