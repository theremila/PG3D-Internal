//! Follow the actual Category -> Mode -> Map -> enabled Battle UI path.
use super::maps::reference;
use super::*;
use crate::sdk::collections;

pub(super) struct NavigationSdk {
    tournament: Option<super::tournament::TournamentSdk>,
    categories: usize,
    category_modes: usize,
    category_selector: usize,
    category_select: Method,
    category_views: usize,
    view_model: Method,
    tournament_class: Class,
    tournament_battle: Method,
    mode_identity: usize,
    selected_mode: usize,
    mode_map_selector: usize,
    mode_selector: usize,
    mode_tabs: usize,
    tab_model: Method,
    tab_click: Method,
    battle_button: usize,
    buttons: super::buttons::ButtonSdk,
    custom_loader: usize,
    custom_view: usize,
}
impl NavigationSdk {
    pub fn resolve(api: &Il2CppApi, game: Image, core: Image) -> Option<Self> {
        let cls = |ns, name| api.class_from_name(game, ns, name);
        let hub = cls("PGCompany.GameModeHub", "GMHMainView")?;
        let category = cls("PGCompany.GameModeHub", "上一七丟且丗丟世丗")?;
        let selector = cls("PGCompany.GameModeHub", "GMHCategorySelector")?;
        let category_view = cls("PGCompany.GameModeHub", "GMHCategoryView")?;
        let entity_view = cls("PGCompany.GameModeHub", "GMHEntityView")?;
        let tournament_class = cls("", "GMHCustomViewTournament")?;
        let modes = cls("PGCompany.GameModeHub", "GMHModeSelector")?;
        let mode_map = cls("PGCompany.GameModeHub", "GMHModeMapSelector")?;
        let mode = cls("PGCompany.GameModeHub", "且丟不丝丐业东丘不")?;
        let tab = cls("PGCompany.GameModeHub", "GMHModeTab")?;
        let loader = cls("", "GMHCustomViewLoader")?;
        Some(Self {
            tournament: super::tournament::TournamentSdk::resolve(api, game),
            categories: api.field_offset(hub, "业丈丅丌丟丄专丐丁")?,
            category_modes: api.field_offset(category, "丌丛丏三不万丂丘上")?,
            category_selector: api.field_offset(hub, "categorySelector")?,
            category_select: api.method_with_signature(category_view, "SelectCategory", &[])?,
            category_views: api.field_offset(selector, "categoryViews")?,
            view_model: api.method_with_signature(entity_view, "一丈丂丆上业业且万", &[])?,
            tournament_class,
            tournament_battle: api.method_with_signature(tournament_class, "U_ToBattle", &[])?,
            mode_identity: api.field_offset(mode, "丏上不业丐专丁七丗")?,
            selected_mode: api.field_offset(hub, "与不丝丌东三丞丞丅")?,
            mode_map_selector: api.field_offset(hub, "modeMapSelector")?,
            mode_selector: api.field_offset(mode_map, "丞且与一上丐七丘丞")?,
            mode_tabs: api.field_offset(modes, "丄丏业丅丘世丘与下")?,
            tab_model: api.method_from_name(tab, "丄丑丈丗一世下下丑", 0)?,
            tab_click: api.method_with_signature(tab, "OnClick", &[])?,
            battle_button: api.field_offset(hub, "buttonBattle")?,
            buttons: super::buttons::ButtonSdk::resolve(api, game, core)?,
            custom_loader: api.field_offset(hub, "customViewLoader")?,
            custom_view: api.field_offset(loader, "一丁丞丏世且丕三丕")?,
        })
    }
    fn identity(&self, model: Object) -> Option<i32> {
        if model.is_null() {
            return None;
        }
        Some(unsafe { memory::read::<i32>(model as usize + self.mode_identity) })
    }
    pub fn select_mode(&self, api: &Il2CppApi, unity: &UnitySdk, hub: Object, mode: i32) -> bool {
        let Some(desired) = crate::core::matchmaking::hub_mode_for_game(mode) else {
            return false;
        };
        let selected = || {
            let current =
                reference(hub, Some(self.selected_mode)).and_then(|model| self.identity(model));
            let screen = if mode == 35 {
                reference(hub, Some(self.custom_loader))
                    .and_then(|loader| reference(loader, Some(self.custom_view)))
                    .filter(|&view| api.object_class(view) == Some(self.tournament_class))
            } else {
                reference(hub, Some(self.mode_map_selector))
            };
            let visible = screen
                .and_then(|component| unity.component_game_object(api, component))
                .and_then(|go| unity.game_object_active_in_hierarchy(api, go));
            // Custom Tournament has no GMHMainView selected-mode model. Reading
            // the classic model here caused SelectCategory to reload it forever.
            let custom_mode = (mode == 35 && screen.is_some()).then_some(desired);
            crate::core::matchmaking::selected_mode_ready(desired, current, custom_mode, visible)
        };
        if selected() {
            return true;
        }
        let Some(categories) = reference(hub, Some(self.categories))
            .and_then(|list| collections::objects(api, list, 64))
        else {
            return false;
        };
        let category = categories.into_iter().find(|&category| {
            reference(category, Some(self.category_modes))
                .and_then(|list| collections::objects(api, list, 64))
                .is_some_and(|modes| {
                    modes
                        .into_iter()
                        .any(|model| self.identity(model) == Some(desired))
                })
        });
        let (Some(category), Some(selector)) =
            (category, reference(hub, Some(self.category_selector)))
        else {
            return false;
        };
        let Some(views) = reference(selector, Some(self.category_views))
            .and_then(|list| collections::objects(api, list, 64))
        else {
            return false;
        };
        let Some(view) = views
            .into_iter()
            .find(|&view| unsafe { api.invoke(self.view_model, view, &mut []) } == category)
        else {
            return false;
        };
        if !unsafe { api.invoke_checked(self.category_select, view, &mut []) } {
            return false;
        }
        if selected() {
            return true;
        }
        let active_selector = reference(hub, Some(self.mode_map_selector))
            .and_then(|component| unity.component_game_object(api, component))
            .and_then(|go| unity.game_object_active_in_hierarchy(api, go));
        if active_selector != Some(true) {
            return false;
        }
        let Some(tabs) = reference(hub, Some(self.mode_map_selector))
            .and_then(|object| reference(object, Some(self.mode_selector)))
            .and_then(|object| reference(object, Some(self.mode_tabs)))
            .and_then(|list| collections::objects(api, list, 64))
        else {
            return false;
        };
        for tab in tabs {
            let active = unity
                .component_game_object(api, tab)
                .and_then(|go| unity.game_object_active_in_hierarchy(api, go));
            if active != Some(true) {
                continue;
            }
            let model = unsafe { api.invoke(self.tab_model, tab, &mut []) };
            if self.identity(model) == Some(desired) {
                if !unsafe { api.invoke_checked(self.tab_click, tab, &mut []) } {
                    return false;
                }
                return selected();
            }
        }
        false
    }
    pub fn prepare_tournament(&self, api: &Il2CppApi, unity: &UnitySdk, hub: Object) -> bool {
        let Some(view) = reference(hub, Some(self.custom_loader))
            .and_then(|loader| reference(loader, Some(self.custom_view)))
            .filter(|&view| api.object_class(view) == Some(self.tournament_class))
        else {
            return false;
        };
        self.tournament
            .as_ref()
            .is_some_and(|tournament| tournament.prepare(api, unity, view))
    }
    pub fn battle(&self, api: &Il2CppApi, unity: &UnitySdk, hub: Object, tournament: bool) -> bool {
        if tournament {
            let Some(view) = reference(hub, Some(self.custom_loader))
                .and_then(|loader| reference(loader, Some(self.custom_view)))
            else {
                return false;
            };
            if api.object_class(view) != Some(self.tournament_class) {
                return false;
            }
            let active = unity
                .component_game_object(api, view)
                .and_then(|go| unity.game_object_active_in_hierarchy(api, go));
            if active != Some(true) {
                return false;
            }
            return unsafe { api.invoke_checked(self.tournament_battle, view, &mut []) };
        }
        let Some(go) = reference(hub, Some(self.battle_button)) else {
            return false;
        };
        self.buttons.click(api, unity, go)
    }
}
