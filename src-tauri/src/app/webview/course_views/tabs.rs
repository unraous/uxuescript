use super::{CourseViews, navigation::NavigationState};
use crate::config::tabs::{Tab, TabsConfig};
use anyhow::{Context, Result, ensure};
use uuid::Uuid;

const LIMIT: usize = 10;

#[derive(serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct CourseTabs {
    pub items: Vec<Tab>,
    pub active: Uuid,
    pub can_open: bool,
    pub navigation: NavigationState,
}

fn can_open(tabs: &TabsConfig) -> bool {
    tabs.items.len() < LIMIT
}

impl CourseViews {
    pub(super) fn snapshot(&self, tabs: &TabsConfig) -> CourseTabs {
        let runtime = self.runtime(tabs.active).expect("激活标签页缺少运行状态");
        CourseTabs {
            navigation: runtime.history.snapshot(),
            items: tabs.items.clone(),
            active: tabs.active,
            can_open: can_open(tabs),
        }
    }
}

pub(super) fn index(tabs: &TabsConfig, id: Uuid) -> Result<usize> {
    tabs.items
        .iter()
        .position(|tab| tab.id == id)
        .with_context(|| format!("标签页 [{id}] 未登记"))
}

pub(super) fn check_open(tabs: &TabsConfig, id: Uuid) -> Result<()> {
    ensure!(can_open(tabs), "最多打开 {LIMIT} 个标签页");
    ensure!(
        !tabs.items.iter().any(|tab| tab.id == id),
        "标签页 [{id}] 已存在"
    );
    Ok(())
}

pub(super) fn after_close(tabs: &TabsConfig, index: usize) -> Result<Uuid> {
    ensure!(tabs.items.len() > 1, "不能关闭最后一个标签页");
    if tabs.items[index].id != tabs.active {
        return Ok(tabs.active);
    }
    Ok(tabs
        .items
        .get(index + 1)
        .unwrap_or_else(|| &tabs.items[index - 1])
        .id)
}

// The last child is frontmost. Never reorder the persisted tab strip.
pub(super) fn startup_order(tabs: &TabsConfig) -> Result<Vec<Uuid>> {
    ensure!(!tabs.items.is_empty(), "课程标签不能为空");
    let active = index(tabs, tabs.active)?;
    let mut ids = Vec::with_capacity(tabs.items.len());
    for tab in &tabs.items {
        ensure!(!ids.contains(&tab.id), "配置中存在重复标签页 [{}]", tab.id);
        ids.push(tab.id);
    }
    ids[active..].rotate_left(1);
    Ok(ids)
}

#[cfg(test)]
#[path = "../../../../tests/unit/app/course_views/tabs.rs"]
mod tests;
