use anyhow::{Context, Result};
use tauri::{Manager, Rect, Webview, WebviewBuilder, WebviewUrl, Window};
use uuid::Uuid;

pub struct Tab {
    /// Generate once and reuse when reopening the tab.
    pub id: Uuid,
    pub name: String,
}

pub struct CourseViews {
    tabs: Vec<Tab>,
}

fn label(id: Uuid) -> String {
    format!("chaoxing-{id}")
}

fn create_webview(window: &Window, id: Uuid, bounds: Rect) -> Result<Webview> {
    let builder = WebviewBuilder::new(label(id), WebviewUrl::External(super::home_url()));

    #[cfg(target_os = "macos")]
    let builder = {
        use objc2_foundation::NSProcessInfo;

        // Older versions would silently use the shared data store.
        let version = NSProcessInfo::processInfo().operatingSystemVersion();
        anyhow::ensure!(version.majorVersion >= 14, "隔离浏览数据需要 macOS 14 或更高版本");
        builder.data_store_identifier(*id.as_bytes())
    };

    #[cfg(not(target_os = "macos"))]
    let builder = builder.data_directory(
        window
            .path()
            .app_local_data_dir()?
            .join("webviews")
            .join(id.to_string()),
    );

    Ok(window.add_child(builder, bounds.position, bounds.size)?)
}

impl CourseViews {
    pub fn new(window: &Window, first_tab: Tab, bounds: Rect) -> Result<Self> {
        create_webview(window, first_tab.id, bounds)?;
        Ok(Self {
            tabs: vec![first_tab],
        })
    }

    pub fn tabs(&self) -> &[Tab] {
        &self.tabs
    }

    pub fn open(&mut self, window: &Window, tab: Tab, bounds: Rect) -> Result<Webview> {
        let webview = create_webview(window, tab.id, bounds)?;
        self.tabs.push(tab);
        Ok(webview)
    }

    pub fn rename(&mut self, id: Uuid, name: String) -> Result<()> {
        let tab = self
            .tabs
            .iter_mut()
            .find(|tab| tab.id == id)
            .with_context(|| format!("标签页 [{id}] 未登记"))?;
        tab.name = name;
        Ok(())
    }

    pub fn close(&mut self, window: &Window, webview_label: &str) -> Result<()> {
        let index = self
            .tabs
            .iter()
            .position(|tab| label(tab.id) == webview_label)
            .with_context(|| format!("WebView [{webview_label}] 未登记"))?;
        anyhow::ensure!(self.tabs.len() > 1, "不能关闭最后一个标签页");
        window
            .get_webview(webview_label)
            .with_context(|| format!("未找到 WebView [{webview_label}]"))?
            .close()?;
        self.tabs.remove(index);
        Ok(())
    }
}
