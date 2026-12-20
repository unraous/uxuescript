use super::*;

#[test]
fn missing_general_settings_use_defaults() {
    let defaults: GeneralConfig = toml::from_str("").unwrap();
    assert!(!defaults.old_home);
    assert!(!defaults.skip_countdown);
    assert_eq!(defaults.label_language, LabelLanguage::En);
    assert_eq!(defaults.concurrency.get(), 10);
    assert_eq!(defaults.batch_size.get(), 5);
}

#[test]
fn general_settings_accept_saved_field_names_and_reject_zero_limits() {
    let config: GeneralConfig =
        toml::from_str("labelLanguage = 'zh'\noldHome = true\nskipCountdown = true\nconcurrency = 2\nbatchSize = 3")
            .unwrap();
    assert_eq!(config.label_language, LabelLanguage::Zh);
    assert!(config.old_home);
    assert!(config.skip_countdown);
    assert_eq!(config.concurrency.get(), 2);
    assert_eq!(config.batch_size.get(), 3);
    for value in ["concurrency = 0", "batchSize = 0"] {
        assert!(toml::from_str::<GeneralConfig>(value).is_err());
    }
}
