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
    origin: Transform,
    release: f32,
    direction: Vec3,
    duration: f32,
    earlier: Option<f32>,
}
impl Recoil {
    /// Damage and the end of combat can arrive together. Hold the visible
    /// pose until the tip and ring meet, then let the usual glide take the
    /// card to its latest lane or graveyard. The scene keeps its real goal.
    pub(crate) fn goal(&self, destination: Transform, now: f32) -> Transform {
        let mut pose = if now < self.release {
            self.origin
        } else {
            destination
        };
        pose.translation += self.offset(now);
        pose
    }

    /// How far the card is pushed from its place at `now`, as a pulse along the recoil direction with a small lift.
    pub fn offset(&self, now: f32) -> Vec3 {
        // A victim with no return stroke only holds its place. Applying
        // the source's lift here would make a stationary blocker bob.
        if self.direction == Vec3::ZERO {
            return Vec3::ZERO;
        }
        let pulse_at = |start: f32, duration: f32| {
            if now <= start || now >= start + duration {
                return 0.;
            }
            let t = (now - start) / duration;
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

/// Advance and retire effects; the sound follows the ring at contact.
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

/// At most 24 strikes per batch; excess strikes still contribute to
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
    #[cfg(feature = "dev-control")]
    let filmed = crate::staged::filmed();
    #[cfg(not(feature = "dev-control"))]
    let filmed = false;
    // Asked before it is taken: a `mem::take` through the `ResMut` marks the
    // whole duel changed, and this runs on every frame.
    if duel.strikes.is_empty() && duel.impacts.pending.is_empty() {
        return;
    }
    let strikes = std::mem::take(&mut duel.strikes);
    let mut damage = std::mem::take(&mut duel.impacts.pending);
    if filmed {
        // Nothing is drawn on a struck card: its plate says the damage.
        damage.retain(|hit| matches!(hit.target, LineEnd::Seat(_)));
    }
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
    let card = |id| {
        let shown = duel
            .board
            .as_ref()
            .map_or(id, |board| board.drawn_object(id));
        cards
            .iter()
            .find(|(_, c, _)| c.object == id || c.object == shown)
            .map(|(entity, _, t)| (entity, *t))
    };
    let locate = |target| match target {
        LineEnd::Object(id) => card(id).map(|(_, pose)| pose.translation),
        LineEnd::Seat(id) => duel
            .layout
            .as_ref()
            .and_then(|l| l.slot(id))
            .map(|s| crate::combatlines::player_end(&duel, s, lens.as_ref(), step)),
    };
    let mut voiced = [false; 2];
    // Keep even the double strike lookup bounded by the visible batch.
    // A stationary ring takes one slot, a moving strike also has the trail.
    let capacity = if still { paint.room } else { paint.room / 2 };
    let batch = &strikes[..strikes.len().min(capacity).min(24)];
    let has_first = batch.iter().any(|s| s.first);
    for strike in batch {
        let Some((entity, origin)) = card(strike.source) else {
            continue;
        };
        let source = origin.translation;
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
        if !still {
            let release = start + (contact::APPROACH + 0.07) / speed;
            let direction = ((target - source) * Vec3::new(1., 0., 1.)).normalize_or_zero();
            let double = !strike.first
                && has_first
                && batch.iter().any(|s| s.first && s.source == strike.source);
            paint.commands.entity(entity).insert(Recoil {
                started: start,
                origin,
                release,
                direction,
                duration,
                earlier: double.then_some(now),
            });
            // A zero-power blocker or a victim of first strike may have
            // no return stroke of its own. Still keep it under the hit.
            if let LineEnd::Object(id) = strike.target
                && !batch.iter().any(|other| other.source == id)
                && let Some((victim, pose)) = card(id)
                && victim != entity
            {
                paint.commands.entity(victim).insert(Recoil {
                    started: start,
                    origin: pose,
                    release,
                    direction: Vec3::ZERO,
                    duration,
                    earlier: None,
                });
            }
        }
        let index = usize::from(strike.first);
        // Filmed, a stroke runs from print to print and crosses neither.
        let (from, to) = if filmed {
            let into = match strike.target {
                LineEnd::Object(id) => card(id).map_or(1.0, |(_, pose)| pose.scale.x),
                LineEnd::Seat(_) => 0.0,
            };
            contact::between_the_prints((source, origin.scale.x), (target, into))
        } else {
            (source, target)
        };
        paint.strike(
            (!still).then_some(from),
            to,
            start,
            duration,
            strike.first,
            !voiced[index],
            !(filmed && matches!(strike.target, LineEnd::Object(_))),
        );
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
    use baylee_client_core::strike::Strike;
    use baylee_core::ids::ObjectId;

    #[test]
    fn a_mass_attack_reuses_meshes_and_sounds_once_at_contact() {
        for still in [false, true] {
            let mut app = App::new();
            app.init_resource::<Time>()
                .init_resource::<crate::prefs::Prefs>()
                .init_resource::<Duel>()
                .init_resource::<ShownRig>()
                .init_resource::<Assets<Mesh>>()
                .init_resource::<Assets<StandardMaterial>>()
                .add_systems(Update, (animate, age).chain());
            app.world_mut()
                .resource_mut::<crate::prefs::Prefs>()
                .edit()
                .reduce_motion = still;
            let source = ObjectId::new(1, 0);
            let target = ObjectId::new(2, 0);
            for (object, x) in [(source, -2.), (target, 2.)] {
                app.world_mut().spawn((
                    CardVisual { object, count: 1 },
                    Transform::from_xyz(x, 0., 0.),
                ));
            }
            app.world_mut().resource_mut::<Duel>().strikes = vec![
                Strike {
                    source,
                    target: LineEnd::Object(target),
                    first: false,
                };
                40
            ];
            app.update();
            let mut impacts = app.world_mut().query::<&Impact>();
            let mut poses = app.world_mut().query::<(&CardVisual, &Recoil)>();
            if !still {
                // The stationary victim has no strike of its own.
                let victim = poses
                    .iter(app.world())
                    .find(|(c, _)| c.object == target)
                    .unwrap()
                    .1;
                let impact = victim.goal(Transform::IDENTITY, contact::APPROACH);
                assert_eq!(impact.translation, Vec3::new(2., 0., 0.));
            }
            assert_eq!(
                impacts.iter(app.world()).count(),
                if still { 24 } else { 48 }
            );
            assert_eq!(app.world().resource::<Assets<Mesh>>().len(), 4);
            assert_eq!(
                app.world().resource::<Duel>().cues.pending().len(),
                usize::from(still)
            );
            if still {
                assert!(
                    impacts
                        .iter(app.world())
                        .all(|hit| matches!(hit.shape, contact::Shape::Ring))
                );
            }
            app.world_mut()
                .resource_mut::<Time>()
                .advance_by(std::time::Duration::from_millis(200));
            app.update();
            let beats = app.world_mut().resource_mut::<Duel>().cues.take();
            assert_eq!(beats.len(), 1);
            assert_eq!(beats[0].cue, Cue::CombatStrike);
            app.world_mut()
                .resource_mut::<Time>()
                .advance_by(std::time::Duration::from_secs(2));
            app.update();
            assert!(app.world().resource::<Duel>().cues.pending().is_empty());
            assert_eq!(impacts.iter(app.world()).count(), 0);
        }
    }

    #[test]
    fn a_strike_returns_to_the_original_pose_without_drift() {
        let recoil = Recoil {
            started: 2.0,
            origin: Transform::IDENTITY,
            release: 2.23,
            direction: Vec3::X,
            duration: 0.6,
            earlier: None,
        };
        assert!(recoil.offset(1.0).length() < 1e-5);
        assert!(recoil.offset(2.3).x > 0.29);
        assert!(recoil.offset(3.0).length() < 1e-5);
        let graveyard = Transform::from_xyz(8., 0., -3.).with_scale(Vec3::splat(0.5));
        let impact = recoil.goal(graveyard, 2.0 + contact::APPROACH);
        assert!(impact.translation.length() < 0.4);
        assert_eq!(impact.scale, Vec3::ONE);
        assert_eq!(recoil.goal(graveyard, 3.0), graveyard);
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
                    origin: Transform::IDENTITY,
                    release: 0.23,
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
