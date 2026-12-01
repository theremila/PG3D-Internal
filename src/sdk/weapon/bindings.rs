use super::WeaponSdk;

impl WeaponSdk {
    pub(super) fn record_bindings(&self) {
        crate::core::diagnostics::record_event(|| {
            format!(
                "[sdk] weapon damage={} renderers={} projectile_force={} projectile_launch={}",
                self.weapon_get_damage.is_some(),
                self.all_renderers.is_some(),
                self.rocket_settings_get_force.is_some() && self.rocket_settings_off.is_some(),
                self.rocket_get_rigidbody.is_some()
                    && self.rocket_pending_force_off.is_some()
                    && self.rocket_owner_off.is_some(),
            )
        });
    }
}
