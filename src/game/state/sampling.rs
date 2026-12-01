use super::*;

pub(super) struct SnapshotCtx<'a> {
    pub(super) api: &'a Il2CppApi,
    pub(super) sdk: &'a Pg3dSdk,
    pub(super) cfg: &'a Config,
    pub(super) cam: Object,
    pub(super) cam_pos: Vec3,
    pub(super) shot_origin: Vec3,
    pub(super) screen_h: f32,
    pub(super) local_ptr: usize,
    pub(super) local_obj: Object,
    pub(super) local_root: Option<Object>,
    pub(super) aim_resolved: ResolvedAim,
    pub(super) weapon_damage: WeaponDamageProfile,
    pub(super) proj_speed: f32,
    pub(super) proj_gravity: f32,
    pub(super) bullet_mask: Option<i32>,
    pub(super) trace_opts: TraceOptions,
    pub(super) need_esp: bool,
    pub(super) need_vis: bool,
    pub(super) any_hitbox_selected: bool,
}

impl<'a> SnapshotCtx<'a> {
    pub(super) fn build_player(
        &self,
        tracked: &mut TrackedPlayer,
        now: Instant,
    ) -> Option<PlayerEntity> {
        if tracked.ptr == self.local_ptr {
            return None;
        }
        let obj = tracked.ptr as Object;
        if self.sdk.player.is_dead(self.api, obj) {
            return None;
        }

        let is_enemy = self.sdk.player.is_enemy_to(self.api, obj, self.local_obj);
        let group = if is_enemy {
            &self.cfg.esp.enemies
        } else {
            &self.cfg.esp.teammates
        };
        let visible_in_esp = self.need_esp && group.enabled;
        let need_name = visible_in_esp && group.show_name;
        let need_hp = (visible_in_esp && group.show_health)
            || (self.aim_resolved.active && self.aim_resolved.profile.uses_min_damage());
        let visible_in_aim = self.aim_resolved.active
            && self.aim_resolved.profile.targets.players
            && (is_enemy || !self.aim_resolved.team_check);
        if !visible_in_esp && !visible_in_aim {
            return None;
        }

        let head_world = self
            .sdk
            .player
            .head_position(self.api, &self.sdk.unity, obj)
            .or_else(|| {
                self.sdk
                    .unity
                    .component_position(self.api, obj)
                    .map(|p| p.add_y(0.55))
            })?;

        let dist = self.cam_pos.distance(head_world);
        if dist < 1.5 || (dist > group.max_distance && !visible_in_aim) {
            return None;
        }

        // Track translation of the player root so head animation cannot create false lead.
        let motion_pos = self
            .sdk
            .unity
            .component_position(self.api, obj)
            .unwrap_or(head_world);
        tracked.motion.observe(motion_pos, now);

        let is_immune = visible_in_aim
            && self.aim_resolved.ignore_immune
            && self.sdk.player.is_immune(self.api, obj);

        let hitboxes = if visible_in_aim && !is_immune {
            self.sample_hitboxes(
                obj,
                head_world,
                tracked.motion.velocity,
                tracked.motion.acceleration,
            )
        } else {
            [None; 4]
        };

        let head_screen =
            self.sdk
                .camera
                .world_to_screen(self.api, self.cam, head_world, self.screen_h);
        let on_screen = head_screen.is_some();
        if !on_screen && !visible_in_aim {
            return None;
        }

        let fallback = head_screen.unwrap_or([0.0, 0.0]);
        let box_top = self
            .sdk
            .camera
            .world_to_screen(self.api, self.cam, head_world.add_y(0.24), self.screen_h)
            .unwrap_or([fallback[0], fallback[1] - 6.0]);
        let box_bottom = self
            .sdk
            .camera
            .world_to_screen(self.api, self.cam, head_world.add_y(-1.60), self.screen_h)
            .unwrap_or([fallback[0], fallback[1] + 32.0]);

        let (health, max_health, health_known) = if need_hp {
            self.sdk.player.health(self.api, obj)
        } else {
            (100.0, 100.0, false)
        };

        if need_name {
            tracked.refresh_name(self.api, self.sdk, obj, now);
        }

        Some(PlayerEntity {
            kind: crate::core::target_kind::TargetKind::Player,
            on_screen,
            box_top,
            box_bottom,
            hitboxes,
            velocity: tracked.motion.velocity,
            acceleration: tracked.motion.acceleration,
            distance: dist,
            is_enemy,
            is_immune,
            health,
            health_known,
            max_health,
            name: if need_name {
                tracked.name.clone()
            } else {
                String::new()
            },
        })
    }

    fn sample_hitboxes(
        &self,
        obj: Object,
        head_world: Vec3,
        velocity: Vec3,
        acceleration: Vec3,
    ) -> [Option<HitboxPoint>; 4] {
        let profile = self.aim_resolved.profile;
        let uses_min_dmg = profile.uses_min_damage();
        let target_root = self.sdk.unity.component_transform(self.api, obj);
        let absorption = if uses_min_dmg {
            self.sdk
                .player
                .absorption_scale(self.api, obj, self.weapon_damage.ignores_barriers)
                .or_else(|| {
                    diagnostics::record(DiagChannel::ShotTrace, || {
                        "target absorption calculation unavailable".into()
                    });
                    None
                })
        } else {
            None
        };
        let target_headshot = if uses_min_dmg {
            self.sdk
                .weapon
                .target_headshot_scale(self.sdk.player.current_weapon(obj))
        } else {
            1.0
        };

        let mut hitboxes: [Option<HitboxPoint>; 4] = [None; 4];
        for kind in HitboxKind::ALL {
            if !self.hitbox_enabled(profile, kind) {
                continue;
            }
            let idx = kind.index();
            let raw_world = head_world.add_y(HITBOX_Y_OFFSETS[idx]);
            let aim_world = if profile.prediction {
                prediction::predict_intercept_accelerated(
                    self.shot_origin,
                    raw_world,
                    velocity,
                    acceleration,
                    self.proj_speed,
                    self.proj_gravity,
                )
            } else {
                raw_world
            };
            let path = if self.need_vis {
                self.sdk.unity.shot_path(
                    self.api,
                    ShotQuery {
                        from: self.shot_origin,
                        to: raw_world,
                        mask: self.bullet_mask,
                        local_root: self.local_root,
                        target_root,
                        opts: self.trace_opts,
                    },
                )
            } else {
                Some(ShotPath::default())
            };
            let visible = path.is_some_and(ShotPath::is_visible);
            let estimated_damage = if uses_min_dmg {
                self.weapon_damage
                    .estimate(kind == HitboxKind::Head, path)
                    .zip(absorption)
                    .map(|(damage, scale)| {
                        let hs_defense = if kind == HitboxKind::Head {
                            target_headshot
                        } else {
                            1.0
                        };
                        damage * scale * hs_defense
                    })
            } else {
                None
            };
            let screen =
                self.sdk
                    .camera
                    .world_to_screen(self.api, self.cam, aim_world, self.screen_h);
            hitboxes[idx] = Some(HitboxPoint {
                screen,
                world: aim_world,
                raw_world,
                visible,
                estimated_damage,
            });
        }
        hitboxes
    }

    const fn hitbox_enabled(&self, profile: AimProfile, kind: HitboxKind) -> bool {
        if self.any_hitbox_selected {
            profile.hitboxes.is_enabled(kind)
        } else {
            matches!(kind, HitboxKind::Head)
        }
    }
}
