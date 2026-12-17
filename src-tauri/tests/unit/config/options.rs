use super::*;

#[test]
fn new_options_use_a_delay_but_saved_disabled_delay_stays_disabled() {
    assert_eq!(
        serde_json::to_value(OptionsConfig::default()).unwrap(),
        serde_json::json!({
            "muteWebview": true, "lockSpeed": null, "switchingCd": 1.0
        })
    );
    let disabled: OptionsConfig = serde_json::from_str(r#"{"switchingCd":null}"#).unwrap();
    assert_eq!(disabled.switching_cd, None);
    let saved = toml::to_string(&disabled).unwrap();
    assert_eq!(
        toml::from_str::<OptionsConfig>(&saved)
            .unwrap()
            .switching_cd,
        None
    );
    for legacy in [
        "{}",
        r#"{"speedLock":false,"speedValue":2.0}"#,
        r#"{"speedLock":true,"speedValue":2.0}"#,
    ] {
        let options: OptionsConfig = serde_json::from_str(legacy).unwrap();
        assert_eq!(options.lock_speed, None);
        assert_eq!(options.switching_cd, None);
    }
}

#[test]
fn legacy_review_setting_is_ignored_without_resetting_delay() {
    let options: OptionsConfig = toml::from_str("quizReview = true\nswitchingCd = 2.5").unwrap();
    assert_eq!(options.switching_cd, Some(2.5));
    assert!(!toml::to_string(&options).unwrap().contains("quizReview"));
}
