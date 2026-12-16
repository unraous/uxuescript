use super::*;

#[test]
fn every_course_uses_a_uuid_label() {
    assert!(!is_course("chaoxing"));
    assert!(!is_course("third-party-invalid"));
    let id = Uuid::new_v4();
    assert_eq!(label(id), format!("third-party-{id}"));
    assert!(is_course(&label(id)));
    assert!(!is_course("chaoxing-mask"));
}

#[tokio::test]
async fn selection_only_runs_under_cover_and_survives_reveal_failure() {
    use std::cell::RefCell;

    for (failure, expected) in [
        ("cover", &["cover"][..]),
        ("switch", &["cover", "switch", "reveal"][..]),
        ("reveal", &["cover", "switch", "reveal"][..]),
        ("none", &["cover", "switch", "reveal"][..]),
    ] {
        let steps = RefCell::new(Vec::new());
        let step = |name: &'static str| {
            steps.borrow_mut().push(name);
            anyhow::ensure!(name != failure, "failed {name}");
            Ok(())
        };
        let result = transition(
            Uuid::new_v4(),
            |phase| std::future::ready(step(phase)),
            async { step("switch") },
        )
        .await;
        assert_eq!(*steps.borrow(), expected);
        assert_eq!(result.is_ok(), matches!(failure, "none" | "reveal"));
    }
}
