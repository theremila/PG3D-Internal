//! Owned strings only: render thread never touches managed objects.
use parking_lot::RwLock;
use std::sync::OnceLock;
#[derive(Default)]
pub struct AutomationView {
    refresh: crate::core::map_catalog::CatalogRefresh,
    pub mode: Option<i32>,
    pub pending_mode: Option<i32>,
    pub maps: Vec<String>,
    pub status: &'static str,
}
pub fn view() -> &'static RwLock<AutomationView> {
    static VIEW: OnceLock<RwLock<AutomationView>> = OnceLock::new();
    VIEW.get_or_init(|| RwLock::new(AutomationView::default()))
}

impl AutomationView {
    pub fn catalog_due(&mut self, mode: i32, now_ms: u64) -> bool {
        self.refresh.due(mode, now_ms)
    }
}
