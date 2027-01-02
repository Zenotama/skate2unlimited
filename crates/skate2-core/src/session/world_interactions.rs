//! Bridge the reusable action state to the selected player and streamed scene.
use super::{SelectedLiveError, SelectedLiveSession};
use crate::{
    hud_theme::Setting,
    world_interactions::{self as actions, Offer, animation::Bank},
};
use glam::{Mat4, Vec3};

fn joint(p: &crate::character::palette::CharacterPalette, i: usize) -> Option<Vec3> {
    let skin = Mat4::from_cols_array(p.skater_pose()?.get(i)?);
    let bind = Mat4::from_cols_array(p.skinning().hierarchy_inverse_bind_pose.get(i)?).inverse();
    let world = Mat4::from_cols_array(&p.world_transform()?);
    let pos = (world * skin * bind).transform_point3(Vec3::ZERO);
    pos.is_finite().then_some(pos)
}

impl<T, C> SelectedLiveSession<T, C> {
    pub(super) fn interaction_offer(&self, carrying: bool) -> Option<Offer> {
        if !actions::enabled()
            || self.party_play.game.is_some()
            || self.map_flight
            || self.main_menu_pending
            || self.replay_editor_pending
            || self.replay_file_pending.is_some()
            || self.time_travel_stance.is_some()
            || self.trick_guide.is_some()
            || self.sidekick_held()
            || self.online_chat_open()
            || self.public_spot_prompt().is_some()
            || crate::phone_music::open()
            || self
                .inner
                .session_marker
                .as_ref()
                .is_some_and(|m| m.hud.prop.is_some())
            || self
                .career
                .as_ref()
                .or(self.freeskate.challenges.as_ref())
                .is_some_and(|c| c.interaction_busy())
        {
            return None;
        }
        let runtime = self.inner.presentation_runtime.as_ref()?;
        let palette = runtime.palette().ok()?;
        let (position, direction) = self.map_player_pose()?;
        let foot_y = joint(palette, 19)?.y.min(joint(palette, 23)?.y) - 0.09;
        let feet = Vec3::new(position[0], foot_y, position[1]);
        let heading = Vec3::new(direction[0], 0., direction[1]).try_normalize()?;
        let current = self.interactions.current();
        let target = {
            let physical = self.inner.world.as_ref()?.world.lock().ok()?;
            let living = physical.grind_services.living_world().lock().ok()?;
            let props = living.props.as_ref()?;
            let t = props.interactions.nearest(props, feet, heading, current)?;
            // A transferring pedestrian may already be standing here before
            // the native waypoint plugin has acquired its lock.
            if let Some(peds) = living.pedestrian_entities.as_ref() {
                for id in peds.ids() {
                    if let Some(core) = peds.get(id).and_then(|p| p.core.as_ref()) {
                        let d = Vec3::from_slice(&core.transform[3]) - t.point;
                        if d.y.abs() < 1.6 && d.x.hypot(d.z) < 0.48 {
                            return None;
                        }
                    }
                }
            }
            t
        };
        if self.machine_busy(target) {
            return None;
        }
        if feet.distance_squared(target.point) > 2.25 {
            return None;
        }
        let path = |h: f32| {
            (
                (feet + Vec3::Y * h).to_array(),
                (target.point + Vec3::Y * h).to_array(),
            )
        };
        if (feet - target.point).with_y(0.).length_squared() > 0.01 {
            let mut hits = [Err(()); 2];
            self.fragment_batch(&[path(0.38), path(1.17)], 0.14, &mut hits)
                .ok()?;
            if !hits.into_iter().all(|h| matches!(h, Ok(None))) {
                return None;
            }
        }
        if self
            .motion_bank
            .get_or_init(|| Bank::load(&self.inner.assets.as_ref()?.mounts))
            .is_none()
        {
            return None;
        }
        let board_right = if carrying {
            let deck = Mat4::from_cols_array(&palette.deck_world()?).inverse();
            let distance = |hand| -> Option<f32> {
                let p = deck.transform_point3(joint(palette, hand)?);
                Some(
                    (p - p.clamp(Vec3::new(-0.112, 0., -0.40), Vec3::new(0.112, 0., 0.40)))
                        .length_squared(),
                )
            };
            distance(12)? < distance(16)?
        } else {
            false
        };
        let online = self.online.game.as_ref().map(|g| g.id);
        let balance = if online.is_none() {
            self.career
                .as_ref()
                .map(super::career::CareerSession::interaction_cash)
        } else {
            None
        };
        Some(Offer {
            target,
            feet,
            online,
            balance,
            carrying,
            board_right,
        })
    }

    pub(super) fn clear_interactions(&mut self) {
        self.interactions.reset();
        if let Some(r) = self.inner.presentation_runtime.as_mut() {
            r.interaction = None;
        }
    }

    pub(super) fn update_interaction(
        &mut self,
        offer: Option<Offer>,
        pad: Option<crate::input_pad::XboxPadSample>,
        held_board: Option<bool>,
        allow: bool,
    ) -> Result<(), SelectedLiveError> {
        let prefs = crate::hud_theme::current();
        let buttons = pad.map_or(0, |p| p.buttons);
        let tick = self.completed_frames;
        let cancel = !allow
            || !actions::enabled()
            || pad.is_none()
            || self.interactions.attached(tick)
                && pad.is_some_and(|p| {
                    p.buttons & !1 != 0
                        || p.left_x.unsigned_abs() >= 18000
                        || p.left_y.unsigned_abs() >= 18000
                        || p.left_trigger > 60
                        || p.right_trigger > 60
                });
        let price = self.interactions.accept(
            offer,
            tick,
            buttons,
            cancel,
            prefs.index(Setting::InteractionPrompts) == 0,
        );
        if let Some(price) = price
            && !self.collect_drink(price)?
        {
            self.clear_interactions();
            return Ok(());
        }
        let view = self.interactions.view.action;
        let release = if view.tick == actions::DISCARD && prefs.index(Setting::CanPhysics) == 0 {
            self.inner
                .presentation_runtime
                .as_ref()
                .and_then(|r| r.palette().ok())
                .and_then(|p| joint(p, if view.left { 16 } else { 12 }))
                .map(|hand| {
                    let facing = self
                        .map_player_pose()
                        .map_or(Vec3::ZERO, |(_, d)| Vec3::new(d[0], 0., d[1]));
                    (hand, facing)
                })
        } else {
            None
        };
        let mut session = std::mem::take(&mut self.interactions);
        session.debris(tick, release, |a, b| {
            self.fragment_sweep(a.to_array(), b.to_array(), 0.034)
                .map(|h| h.map(|(n, t)| (Vec3::from_array(n), t)))
        });
        self.interactions = session;
        if let Some(r) = self.inner.presentation_runtime.as_mut() {
            r.interaction = self.interactions.current().and_then(|target| {
                Some(actions::animation::Motion {
                    bank: self.motion_bank.get()?.clone()?,
                    target,
                    action: self.interactions.view.action,
                    carrying: held_board?,
                    pass: self.interactions.handoff(tick),
                })
            });
        }
        Ok(())
    }
}
