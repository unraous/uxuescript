pub mod general;
pub mod llm;
pub mod options;
pub mod path;
pub mod tabs;
pub mod theme;

use general::GeneralConfig;
use llm::LLMConfig;
use options::OptionsConfig;
use path::PathsConfig;
use tabs::TabsConfig;
use theme::ThemeConfig;

use anyhow::Result;
use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

#[derive(Serialize, Deserialize, Debug)]
#[serde(default)]
pub struct Config {
    // The log plugin reads CONFIG before it can report startup failures.
    #[serde(skip)]
    pub(crate) load_warning: Option<String>,
    pub version: String,
    pub tabs: Mutex<TabsConfig>,
    pub log_level: Mutex<log::LevelFilter>,
    pub paths: PathsConfig,
    pub options: Mutex<OptionsConfig>,
    pub general: Mutex<GeneralConfig>,
    pub theme: Mutex<ThemeConfig>,
    pub llm: LLMConfig,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            load_warning: None,
            version: env!("CARGO_PKG_VERSION").into(),
            tabs: Mutex::default(),
            log_level: Mutex::new(if cfg!(debug_assertions) {
                log::LevelFilter::Debug
            } else {
                log::LevelFilter::Info
            }),
            paths: PathsConfig::default(),
            options: Mutex::new(OptionsConfig::default()),
            general: Mutex::new(GeneralConfig::default()),
            theme: Mutex::new(ThemeConfig::default()),
            llm: LLMConfig::default(),
        }
    }
}

impl Config {
    fn parse(content: &str) -> Result<Self> {
        let mut config: toml::Table = toml::from_str(content)?;
        let metadata = config.remove("metadata");
        let version_changed = config
            .get("version")
            .or_else(|| metadata.as_ref().and_then(|value| value.get("version")))
            .and_then(toml::Value::as_str)
            != Some(env!("CARGO_PKG_VERSION"));
        // 兼容旧 metadata 中的日志级别与版本；未记录版本的配置在首次升级时刷新预设。
        if let Some(level) = metadata.and_then(|value| value.get("logLevel").cloned()) {
            config.entry("log_level").or_insert(level);
        }
        let mut config: Self = config.try_into()?;
        let providers = config.llm.providers.get_mut();
        for (id, preset) in LLMConfig::default().providers.into_inner() {
            // 已保存的 provider 映射不会自动包含后续新增的内置项，同版本加载时也需补齐。
            let provider = providers.entry(id).or_insert_with(|| preset.clone());
            if version_changed && !provider.is_custom {
                let selected = provider
                    .chosen_model
                    .and_then(|index| provider.models.get(index));
                provider.chosen_model = selected
                    .and_then(|name| preset.models.iter().position(|model| model == name))
                    .or(preset.chosen_model);
                provider.models = preset.models;
            }
        }
        config.version = env!("CARGO_PKG_VERSION").into();
        Ok(config)
    }

    fn load_from(mut default: Self) -> Self {
        let warning = match std::fs::read_to_string(&default.paths.files["config"]) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return default,
            Err(error) => format!("读取 config.toml 失败: {error}"),
            Ok(content) => match Self::parse(&content) {
                Ok(config) => return config,
                // A TOML error's Display can include the source line and credentials.
                Err(_) => "解析 config.toml 失败，请检查 TOML 格式和配置字段".to_owned(),
            },
        };
        default.load_warning = Some(warning);
        default
    }

    fn load() -> Self {
        Self::load_from(Self::default())
    }

    fn write(&self, content: String) -> Result<()> {
        use std::io::Write;

        // A fallback account list cannot authorize deletion of the original profiles.
        if let Some(warning) = &self.load_warning {
            anyhow::bail!("{warning}，本次运行暂停保存，请修复配置后重启");
        }
        let path = &self.paths.files["config"];
        // Replace only after the complete file is ready, including on a failed reset.
        let mut pending =
            tempfile::NamedTempFile::new_in(path.parent().unwrap_or(std::path::Path::new(".")))?;
        pending.write_all(content.as_bytes())?;
        pending.persist(path)?;
        log::info!("配置已保存到 {}", self.paths.files["config"].display());
        Ok(())
    }

    pub fn save(&self) -> Result<()> {
        self.write(toml::to_string_pretty(self)?)
    }

    pub(crate) fn reset(&self, tabs: TabsConfig, factory: bool) -> Result<()> {
        if factory {
            let defaults = Self {
                tabs: Mutex::new(tabs),
                paths: self.paths.clone(),
                ..Self::default()
            };
            self.write(toml::to_string_pretty(&defaults)?)?;
            *self.general.lock() = defaults.general.into_inner();
            *self.theme.lock() = defaults.theme.into_inner();
            *self.options.lock() = defaults.options.into_inner();
            *self.log_level.lock() = defaults.log_level.into_inner();
            *self.llm.active_provider.lock() = defaults.llm.active_provider.into_inner();
            *self.llm.providers.lock() = defaults.llm.providers.into_inner();
            *self.tabs.lock() = defaults.tabs.into_inner();
        } else {
            let mut snapshot = toml::Table::try_from(self)?;
            snapshot.insert("tabs".into(), toml::Value::try_from(&tabs)?);
            self.write(toml::to_string_pretty(&snapshot)?)?;
            *self.tabs.lock() = tabs;
        }
        Ok(())
    }
}

pub static CONFIG: LazyLock<Config> = LazyLock::new(Config::load);

#[cfg(test)]
#[path = "../tests/unit/config.rs"]
mod tests;
