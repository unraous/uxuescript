pub mod llm;

use super::CommandsResult;

use crate::app::webview::course_views::CourseViews;
use crate::config::general::GeneralConfig;
use crate::config::{CONFIG, options::OptionsConfig, path::PathsConfig, theme::ThemeName};
use tauri::{State, Window};

#[uxs_commands::command]
pub fn log_level() -> String {
    CONFIG.log_level.lock().to_string()
}

#[uxs_commands::command]
pub fn set_log_level(level: String) -> CommandsResult<()> {
    *CONFIG.log_level.lock() = level
        .parse()
        .map_err(|_| anyhow::anyhow!("无效的日志级别"))?;
    Ok(())
}

#[uxs_commands::command]
pub async fn clear_webview_data(
    window: Window,
    views: State<'_, CourseViews>,
) -> CommandsResult<()> {
    views.reset(&window, false).await?;
    Ok(())
}

#[uxs_commands::command]
pub async fn factory_reset(window: Window, views: State<'_, CourseViews>) -> CommandsResult<()> {
    views.reset(&window, true).await?;
    Ok(())
}

#[uxs_commands::command(webview = "mask")]
pub fn general() -> GeneralConfig {
    *CONFIG.general.lock()
}

#[uxs_commands::command]
pub fn set_general(general: GeneralConfig) {
    *CONFIG.general.lock() = general;
    log::info!("通用配置已更新: {general:?}");
}

/// Return the selected color theme for the main and mask WebViews.
#[uxs_commands::command(webview = "mask")]
pub fn current_theme() -> ThemeName {
    CONFIG.theme.lock().name
}

/// Select a supported color theme in memory; save_config persists it with the other settings.
#[uxs_commands::command]
pub fn set_theme(name: ThemeName) {
    log::debug!("正在设置主题: {name:?}");
    CONFIG.theme.lock().name = name;
}

#[uxs_commands::command(webview = "chaoxing")]
pub fn options() -> OptionsConfig {
    *CONFIG.options.lock()
}

#[uxs_commands::command]
pub fn set_options(options: OptionsConfig) {
    *CONFIG.options.lock() = options;
    log::info!("成功设置配置信息: {:?}", options);
}

/// 将内存中的全局配置持久化保存至本地文件。
#[uxs_commands::command]
pub fn save_config(views: State<'_, CourseViews>) -> CommandsResult<()> {
    views
        .save_config()
        .inspect_err(|error| log::error!("保存配置失败: {error}"))?;
    Ok(())
}

#[uxs_commands::command]
pub fn paths() -> PathsConfig {
    CONFIG.paths.clone()
}
