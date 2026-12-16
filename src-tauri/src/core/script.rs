use super::url::{Type, classify};

use crate::app::webview::course_views::CourseViews;

use tauri::{Emitter, Manager};

macro_rules! include_script {
    ($name:literal) => {
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../dist/scripts/embedded/",
            $name
        ))
    };
}

pub(crate) use include_script;

/// 根据 URL 类型获取对应的 JavaScript 静态脚本内容。
pub fn obtain(t: Type) -> Option<&'static str> {
    match t {
        Type::Course => Some(include_script!("core.js")),
        Type::Work => Some(include_script!("work.js")),
        Type::Exam => Some(include_script!("exam.js")),
        Type::Login => Some(include_script!("click-auto-login.js")),
        _ => None,
    }
}

/// 页面开始导航时结束旧确认框，加载完成后根据 URL 类型注入对应的脚本。
pub fn load_on(webview: tauri::Webview, payload: tauri::webview::PageLoadPayload, id: uuid::Uuid) {
    let views = webview.state::<CourseViews>();
    if let tauri::webview::PageLoadEvent::Started = payload.event() {
        views.cancel_prompt(id);
        return;
    }
    if let tauri::webview::PageLoadEvent::Finished = payload.event() {
        let url = payload.url();
        let Some(navigation) = views.record(id, url.clone()) else {
            log::debug!("[tabs] [{id}] 视图已关闭，忽略加载回调 | URL={url}");
            return;
        };
        let url_type = classify(url);
        let active = views.is_active(id);
        if active {
            if let Err(error) = webview.emit_to("main", "navigation-update", (id, navigation)) {
                log::error!("[tabs] [{id}] 导航状态推送失败: {error}");
            }
            if let Err(error) = webview.emit_to("main", "status-update", ()) {
                log::warn!("[tabs] [{id}] 课程状态刷新通知失败: {error}");
            }
        }

        let state = if active { "前台" } else { "后台" };
        let injection = match obtain(url_type).map(|script| webview.eval(script)) {
            Some(Ok(())) => "已提交",
            Some(Err(error)) => {
                log::error!(
                    "[tabs] [{id}] {state}加载完成 | 类型={url_type:?} | 注入失败: {error}"
                );
                log::debug!("[tabs] [{id}] 注入失败页面 | URL={url}");
                return;
            }
            None if url_type == Type::Other => "未匹配页面规则",
            None => "无专用脚本",
        };
        log::debug!(
            "[tabs] [{id}] {state}加载完成 | 类型={url_type:?} | 注入={injection} | URL={url}"
        );
    }
}
