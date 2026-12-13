//! Short, bounded combat gestures. Geometry and sound share the same clock.
use crate::{
    Duel,
    table::{CardVisual, DuelStage, Lens, ShownRig, TABLE_Y},
};
use baylee_client_core::{combat::LineEnd, cue::Cue};
use bevy::prelude::*;

mod contact;
mod hits;
pub use hits::Hits;

/// Added to the glide's goal, never accumulated into a card's resting pose.
#[derive(Component)]
pub struct Recoil {
    started: f32,
    direction: Vec3,
    duration: f32,
    earlier: Option<f32>,
}
impl Recoil {
    /// How far the card is pushed from its place at `now`, as a pulse along the recoil direction with a small lift.
    pub fn offset(&self, now: f32) -> Vec3 {
        let pulse_at = |start: f32, duration: f32| {
            let t = ((now - start) / duration).clamp(0.0, 1.0);
            (std::f32::consts::PI * t).sin().powi(2)
        };
        let pulse = pulse_at(self.started, self.duration)
            + self
                .earlier
                .map_or(0.0, |start| pulse_at(start, self.duration * (0.30 / 0.62)));
        self.direction * pulse * 0.30 + Vec3::Y * pulse * 0.075
    }
}
/// A short flash at a point of contact in combat, aged and retired by [`age`].
#[derive(Component)]
pub struct Impact {
    started: f32,
    duration: f32,
    first: bool,
    cue: bool,
    shape: contact::Shape,
}

/// Advance and retire effects; sound is emitted when the gesture begins.
pub fn age(
    mut commands: Commands,
    time: Res<Time>,
    prefs: Res<crate::prefs::Prefs>,
    mut duel: ResMut<Duel>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    recoils: Query<(Entity, &Recoil)>,
    mut impacts: Query<
        (
            Entity,
            &mut Impact,
            &mut Transform,
            &MeshMaterial3d<StandardMaterial>,
        ),
        Without<CardVisual>,
    >,
) {
    let now = time.elapsed_secs();
    let still = prefs.all().reduce_motion;
    for (entity, recoil) in &recoils {
        if now >= recoil.started + recoil.duration || still {
            commands.entity(entity).remove::<Recoil>();
        }
    }
    for (entity, mut hit, mut at, material) in &mut impacts {
        let elapsed = now - hit.started;
        if elapsed < 0.0 {
            continue;
        }
        if hit.cue {
            duel.cues.push_impact(
                if hit.first {
                    Cue::FirstStrike
                } else {
                    Cue::CombatStrike
                },
                at.translation.x,
                at.translation.z,
            );
            hit.cue = false;
        }
        let t = elapsed / hit.duration;
        if t >= 1.0 {
            commands.entity(entity).despawn();
            continue;
        }
        let alpha = hit.shape.pose(&mut at, t, still);
        if let Some(mut mat) = materials.get_mut(&material.0) {
            mat.base_color.set_alpha(alpha);
        }
    }
}

/// At most 24 simultaneous combatants; excess strikes still contribute to
/// the game's numbers. Shared meshes and transient materials keep costs bounded.
#[allow(clippy::too_many_arguments)]
pub fn animate(
    mut commands: Commands,
    time: Res<Time>,
    prefs: Res<crate::prefs::Prefs>,
    mut duel: ResMut<Duel>,
    shown: Res<ShownRig>,
    windows: Query<&Window>,
    settings: Option<Res<crate::settings::ClientSettings>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    cards: Query<(Entity, &CardVisual, &Transform), Without<Impact>>,
    impacts: Query<Entity, With<Impact>>,
    mut geometry: Local<Option<[Handle<Mesh>; 4]>>,
) {
    let now = time.elapsed_secs();
    let step = settings.as_ref().map_or(1.0, |s| s.text_size.factor());
    let still = prefs.all().reduce_motion;
    // Asked before it is taken: a `mem::take` through the `ResMut` marks the
    // whole duel changed, and this runs on every frame.
    if duel.strikes.is_empty() && duel.impacts.pending.is_empty() {
        return;
    }
    let strikes = std::mem::take(&mut duel.strikes);
    let damage = std::mem::take(&mut duel.impacts.pending);
    let speed = prefs.all().motion_speed.factor();
    let lens = shown
        .rig()
        .zip(windows.single().ok())
        .map(|(rig, w)| Lens::new(rig, Vec2::new(w.width(), w.height())));
    let mut paint = contact::Painter {
        commands: &mut commands,
        geometry: geometry.get_or_insert_with(|| contact::geometry(&mut meshes)),
        materials: &mut materials,
        room: 64usize.saturating_sub(impacts.iter().count()),
        speed,
    };
    let locate = |target| match target {
        LineEnd::Object(id) => {
            let shown = duel
                .board
                .as_ref()
                .map_or(id, |board| board.drawn_object(id));
            cards
                .iter()
                .find(|(_, c, _)| c.object == id || c.object == shown)
                .map(|(_, _, t)| t.translation)
        }
        LineEnd::Seat(id) => duel
            .layout
            .as_ref()
            .and_then(|l| l.slot(id))
            .map(|s| crate::combatlines::player_end(&duel, s, lens.as_ref(), step)),
    };
    let mut voiced = [false; 2];
    let first_sources: Vec<_> = strikes
        .iter()
        .filter(|s| s.first)
        .map(|s| s.source)
        .collect();
    let has_first = !first_sources.is_empty();
    let capacity = paint.room / 2;
    for strike in strikes.into_iter().take(capacity.min(24)) {
        let Some((entity, _, source)) = cards.iter().find(|(_, c, _)| c.object == strike.source)
        else {
            continue;
        };
        let Some(target) = locate(strike.target) else {
            continue;
        };
        let start = now
            + if !strike.first && has_first {
                0.32 / speed
            } else {
                0.0
            };
        let duration = if strike.first { 0.40 } else { 0.62 } / speed;
        let direction = Vec3::new(
            target.x - source.translation.x,
            0.0,
            target.z - source.translation.z,
        )
        .normalize_or_zero();
        if !still {
            paint.commands.entity(entity).insert(Recoil {
                started: start,
                direction,
                duration,
                earlier: (!strike.first && first_sources.contains(&strike.source)).then_some(now),
            });
        }
        let index = usize::from(strike.first);
        paint.strike(target, start, duration, strike.first, !voiced[index]);
        voiced[index] = true;
    }
    if !still {
        paint.confirmed(damage, now, locate);
    }
}

fn impact_color(first: bool) -> Color {
    if first {
        Color::srgb(1.0, 0.84, 0.42)
    } else {
        Color::srgb(1.0, 0.40, 0.13)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_strike_returns_to_the_original_pose_without_drift() {
        let recoil = Recoil {
            started: 2.0,
            direction: Vec3::X,
            duration: 0.6,
            earlier: None,
        };
        assert!(recoil.offset(1.0).length() < 1e-5);
        assert!(recoil.offset(2.3).x > 0.29);
        assert!(recoil.offset(3.0).length() < 1e-5);
    }
    /// No strike, no write: the duel stays unchanged from frame to frame.
    /// Red while the strikes were taken through the `ResMut` every frame.
    #[test]
    fn a_frame_without_strikes_leaves_the_duel_unchanged() {
        let mut app = App::new();
        app.init_resource::<Time>()
            .init_resource::<crate::prefs::Prefs>()
            .init_resource::<Duel>()
            .init_resource::<ShownRig>()
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .add_systems(Update, animate);
        app.update();
        let tick = app.world().read_change_tick();
        app.update();
        let duel = app.world().resource_ref::<Duel>();
        assert!(
            !duel
                .last_changed()
                .is_newer_than(tick, app.world().read_change_tick()),
            "a frame with no strike wrote the duel"
        );
    }

    #[test]
    fn reduced_motion_keeps_cards_at_their_resting_pose() {
        let mut app = App::new();
        app.init_resource::<Time>()
            .init_resource::<crate::prefs::Prefs>()
            .add_systems(Update, crate::table::glide);
        app.world_mut()
            .resource_mut::<crate::prefs::Prefs>()
            .edit()
            .reduce_motion = true;
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_secs_f32(0.3));
        let target = Transform::from_xyz(2.0, 0.1, 4.0);
        let e = app
            .world_mut()
            .spawn((
                target,
                crate::table::Motion { target },
                Recoil {
                    started: 0.0,
                    direction: Vec3::X,
                    duration: 0.6,
                    earlier: None,
                },
            ))
            .id();
        app.update();
        assert_eq!(*app.world().get::<Transform>(e).unwrap(), target);
    }
}
