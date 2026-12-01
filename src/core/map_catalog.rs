#[derive(Default)]
pub struct CatalogRefresh {
    mode: Option<i32>,
    sampled_ms: Option<u64>,
}
impl CatalogRefresh {
    pub fn due(&mut self, mode: i32, now_ms: u64) -> bool {
        if self.mode == Some(mode)
            && self
                .sampled_ms
                .is_some_and(|last| now_ms.saturating_sub(last) < 1_000)
        {
            return false;
        }
        self.mode = Some(mode);
        self.sampled_ms = Some(now_ms);
        true
    }
}

pub fn collect_names(entries: impl IntoIterator<Item = Option<String>>) -> Vec<String> {
    let mut names = Vec::new();
    for entry in entries.into_iter().flatten() {
        let name = entry.trim();
        if !name.is_empty() && !names.iter().any(|existing| existing == name) {
            names.push(name.to_owned());
        }
    }
    names
}

#[cfg(test)]
#[path = "../../tests/automation/catalog_names.rs"]
mod tests;
