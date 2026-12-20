use super::*;

#[test]
fn skipping_countdown_only_removes_reading_time() {
    for (skip, expected) in [(false, Some(5)), (true, None)] {
        let options = ConfirmOptions {
            title: Some("课程开始".into()),
            read_seconds: Some(5),
            confirm_label: Some("开始".into()),
            cancel_label: Some("取消".into()),
        };
        let prompt = confirmation("提示".into(), Some(options), skip);
        assert_eq!(prompt.message, "提示");
        let options = prompt.options.unwrap();
        assert_eq!(options.read_seconds, expected);
        assert_eq!(options.title.as_deref(), Some("课程开始"));
        assert_eq!(options.confirm_label.as_deref(), Some("开始"));
        assert_eq!(options.cancel_label.as_deref(), Some("取消"));
        assert!(confirmation("提示".into(), None, skip).options.is_none());
    }
}
