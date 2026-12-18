use objc2_app_kit::{NSWindow, NSWindowButton, NSWindowDidEnterFullScreenNotification};
use objc2_foundation::{NSNotification, NSNotificationCenter};
use std::ptr::NonNull;
use tauri::{App, TitleBarStyle, Window, WindowBuilder, Wry};

// 全屏后 AppKit 会把原生按钮移到独立子窗口，鼠标触顶时重新显示该窗口。
fn hide_fullscreen_titlebar(note: NonNull<NSNotification>) {
    // AppKit 在主线程同步发送通知，object 是注册时指定的主窗口。
    let notification = unsafe { note.as_ref() };
    let Some(window) = notification
        .object()
        .and_then(|obj| obj.downcast::<NSWindow>().ok())
    else {
        log::warn!("进入全屏通知缺少 NSWindow");
        return;
    };
    let Some(bar) = window
        .standardWindowButton(NSWindowButton::CloseButton)
        .and_then(|button| button.window())
        .filter(|bar| bar.parentWindow().as_deref() == Some(&*window))
    else {
        log::warn!("未找到主窗口的全屏标题栏子窗口");
        return;
    };
    let Some(content) = bar.contentView() else {
        log::warn!("全屏标题栏子窗口缺少内容视图");
        return;
    };
    // AppKit 会在悬停时重设窗口透明度，因此隐藏内容并让点击穿透到自定义按钮。
    content.setHidden(true);
    bar.setHasShadow(false);
    bar.setIgnoresMouseEvents(true);
    log::debug!(
        "全屏标题栏内容隐藏: {}, 鼠标穿透: {}",
        content.isHidden(),
        bar.ignoresMouseEvents()
    );
}

pub(super) fn build(builder: WindowBuilder<'_, Wry, App>) -> tauri::Result<Window> {
    let window = builder
        .title_bar_style(TitleBarStyle::Overlay)
        .hidden_title(true)
        .build()?;
    // setup 在主线程执行，Tauri 窗口在访问原生按钮期间持有 NSWindow。
    let native = unsafe { &*window.ns_window()?.cast::<NSWindow>() };
    for kind in [
        NSWindowButton::CloseButton,
        NSWindowButton::MiniaturizeButton,
        NSWindowButton::ZoomButton,
    ] {
        if let Some(button) = native.standardWindowButton(kind) {
            button.setHidden(true);
        }
    }

    let on_enter = block2::RcBlock::new(hide_fullscreen_titlebar);
    // 唯一主窗口与应用同生命周期。通知中心持有回调，回调不持有窗口。
    unsafe {
        let _observer = NSNotificationCenter::defaultCenter()
            .addObserverForName_object_queue_usingBlock(
                Some(NSWindowDidEnterFullScreenNotification),
                Some(native),
                None,
                &on_enter,
            );
    }
    Ok(window)
}
