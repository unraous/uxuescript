use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, specta::Type)]
pub struct Tab {
    pub id: Uuid,
    pub name: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct TabsConfig {
    pub active: Uuid,
    pub items: Vec<Tab>,
}

impl Default for TabsConfig {
    fn default() -> Self {
        let active = Uuid::new_v4();
        Self {
            active,
            items: vec![Tab {
                id: active,
                name: "学习通首页".into(),
            }],
        }
    }
}
