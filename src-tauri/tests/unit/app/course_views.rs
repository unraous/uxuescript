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
