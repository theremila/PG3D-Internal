use super::*;

// Reads only named, runtime-resolved reference fields; no hardcoded List<T> layout.
pub(super) fn reference(object: Object, offset: Option<usize>) -> Option<Object> {
    if object.is_null() {
        return None;
    }
    let value = unsafe { memory::read::<Object>(object as usize + offset?) };
    (!value.is_null()).then_some(value)
}

impl AutomationSdk {
    fn tabs(&self, api: &Il2CppApi, hub: Object) -> Option<(Object, Method, usize)> {
        let selectors = reference(hub, self.hub_selector)?;
        let selector = reference(selectors, self.map_selector)?;
        let list = reference(selector, self.map_tabs)?;
        let class = api.object_class(list)?;
        let count = api.method_with_signature(class, "get_Count", &[])?;
        let item = api.method_with_signature(class, "get_Item", &["System.Int32"])?;
        let count = unsafe { api.unbox::<i32>(api.invoke(count, list, &mut [])) }?;
        (0..=512)
            .contains(&count)
            .then_some((list, item, count as usize))
    }

    fn tab(&self, api: &Il2CppApi, list: Object, item: Method, index: usize) -> Option<Object> {
        let mut index = index as i32;
        let tab = unsafe { api.invoke(item, list, &mut [(&mut index as *mut i32).cast()]) };
        (!tab.is_null()).then_some(tab)
    }

    fn selector(&self, hub: Object) -> Option<Object> {
        reference(reference(hub, self.hub_selector)?, self.map_selector)
    }
    fn selector_mode_ready(&self, hub: Object, mode: i32) -> bool {
        let actual = self
            .selector(hub)
            .and_then(|selector| reference(selector, self.map_mode))
            .zip(self.map_mode_id)
            .map(|(model, offset)| unsafe { memory::read::<i32>(model as usize + offset) });
        crate::core::matchmaking::hub_mode_for_game(mode)
            .is_some_and(|expected| actual == Some(expected))
    }
    fn model_name(&self, api: &Il2CppApi, model: Object) -> Option<String> {
        let method = api.virtual_method(model, self.map_name?)?;
        let text = unsafe { api.invoke(method, model, &mut []) };
        unsafe { api.read_string(text) }
            .map(|name| name.trim().to_owned())
            .filter(|name| !name.is_empty())
    }
    fn tab_name(&self, api: &Il2CppApi, tab: Object) -> Option<String> {
        let model = unsafe { api.invoke(self.map_model?, tab, &mut []) };
        self.model_name(api, model)
    }
    /// Native per-mode models are independent of pooled or not-yet-created map tabs.
    pub fn map_names(&self, api: &Il2CppApi, hub: Object, mode: i32) -> Option<Vec<String>> {
        if !self.selector_mode_ready(hub, mode) {
            return None;
        }
        let models = reference(self.selector(hub)?, self.map_models)?;
        let models = crate::sdk::collections::objects(api, models, 512)?;
        Some(crate::core::map_catalog::collect_names(
            models.into_iter().map(|model| self.model_name(api, model)),
        ))
    }

    /// Use the game's tab callback instead of assuming whether an integer is an ID or index.
    pub fn select_map_named(&self, api: &Il2CppApi, hub: Object, mode: i32, name: &str) -> bool {
        if !self.selector_mode_ready(hub, mode) {
            return false;
        }
        if name.is_empty() {
            return true;
        }
        let (Some((list, item, count)), Some(click)) = (self.tabs(api, hub), self.map_click) else {
            return false;
        };
        for index in 0..count {
            if let Some(tab) = self.tab(api, list, item, index)
                && self.tab_name(api, tab).as_deref() == Some(name)
            {
                return unsafe { api.invoke_checked(click, tab, &mut []) };
            }
        }
        false
    }
}
