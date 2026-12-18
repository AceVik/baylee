//! A lost seat's last visible cards, detached from input and the board diff.
//! They retain the existing `DuelStage` lifetime, including all face children.

use super::{CameraRig, Lens, ObjectId, Placing, PlayerId};
use crate::elimination::{Burst, Bursts, DURATION};
use bevy::prelude::*;

/// Flight after impact. Even the far corner of the viewport gets a full arc.
const FLIGHT: f32 = 0.56;

/// The launch pose is immutable. Sample the wave's clock directly so that a
/// slow frame neither delays the impact nor integrates through the tabletop.
#[derive(Component)]
pub struct Thrown {
    owner: PlayerId,
    start: Transform,
    impact: f32,
    travel: Vec3,
    spin: f32,
}

impl Thrown {
    pub(super) fn launch(
        owner: PlayerId,
        id: ObjectId,
        start: Transform,
        rig: CameraRig,
        burst: Burst,
    ) -> Option<Self> {
        if burst.age >= DURATION || burst.size.min_element() <= 0.0 {
            return None;
        }
        let lens = Lens::new(rig, burst.size);
        let at = lens.project_world(start.translation)?;
        let impact = burst.arrival(at);
        if !impact.is_finite() || impact >= DURATION || burst.age >= impact + FLIGHT {
            return None;
        }
        // Project a radial screen-space step onto the card's own plane. This
        // works at a rotated seat and from either side of the table. Slightly
        // different throws break up a row without drawing from the game RNG.
        let phase = f32::from(id.slot().wrapping_mul(2_654_435_761).to_be_bytes()[0]) / 255.0;
        let direction = (at - burst.origin).try_normalize().unwrap_or(Vec2::NEG_Y);
        let distance = lens.window().length() * (0.25 + phase * 0.13);
        let end = lens.on_plane(at + distance * direction, start.translation.y)?;
        let travel = end - start.translation;
        travel.is_finite().then_some(Self {
            owner,
            start,
            impact,
            travel,
            spin: (if phase < 0.5 { -1.0 } else { 1.0 }) * (2.2 + phase * 2.8),
        })
    }

    fn sample(&self, age: f32) -> Option<Transform> {
        let t = (age - self.impact) / FLIGHT;
        if age >= DURATION || t >= 1.0 {
            return None;
        }
        if t <= 0.0 {
            return Some(self.start);
        }
        let arc = 4.0 * t * (1.0 - t);
        let lift = (self.travel.length() * 0.2).min(2.4 * self.start.scale.x);
        let mut pose = self.start;
        pose.translation += self.travel * (t * (1.6 - 0.6 * t)) + Vec3::Y * (lift * arc);
        pose.rotation = Quat::from_rotation_y(self.spin * t)
            * pose.rotation
            * Quat::from_rotation_x(arc * self.spin.signum() * 0.93);
        // Collapse only at the tail. A grounded child shadow inverts this
        // transform, so even the last rendered frame must be nonsingular.
        pose.scale *= ((1.0 - t) * 2.5).clamp(0.01, 1.0);
        Some(pose)
    }
}

/// The ordinary glide no longer owns these meshes. Dropping the burst on a
/// replay seek also drops its detached visuals before the next render.
pub(crate) fn scatter(
    mut commands: Commands,
    bursts: Option<Res<Bursts>>,
    prefs: Res<crate::prefs::Prefs>,
    placing: Option<Res<Placing>>,
    mut cards: Query<(Entity, &Thrown, &mut Transform)>,
) {
    let still = prefs.all().reduce_motion || placing.is_some_and(|p| p.active());
    for (entity, flight, mut pose) in &mut cards {
        if !still
            && let Some(wave) = bursts.as_ref().and_then(|b| b.hit(flight.owner))
            && let Some(next) = flight.sample(wave.age)
        {
            pose.set_if_neq(next);
        } else {
            commands.entity(entity).despawn();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wave_waits_for_impact_then_flings_outward_at_any_camera_yaw() {
        for yaw in [0.0, 1.3, -2.7] {
            let rig = CameraRig { yaw, ..default() };
            let lens = Lens::new(rig, Vec2::new(1920., 1080.));
            let start = Transform::from_xyz(0.6, 0.2, -1.3);
            let at = lens.project_world(start.translation).unwrap();
            let origin = at - Vec2::new(280., 93.);
            let wave = Burst {
                origin,
                size: lens.window(),
                age: 0.,
            };
            let impact = wave.arrival(at);
            let flight =
                Thrown::launch(PlayerId::new(0), ObjectId::new(13, 0), start, rig, wave).unwrap();
            assert_eq!(flight.sample(0.0), Some(start));
            assert_eq!(flight.sample(impact), Some(start));
            let mid = flight.sample(impact + FLIGHT * 0.5).unwrap();
            assert!(mid.translation.y > start.translation.y);
            assert!(
                lens.project_world(mid.translation)
                    .unwrap()
                    .distance(origin)
                    > at.distance(origin)
            );
            assert_ne!(mid.rotation, start.rotation);
            let tail = flight.sample(impact + FLIGHT * 0.99).unwrap();
            assert!(tail.scale.x > 0. && tail.scale.x < start.scale.x);
            assert!(flight.sample(impact + FLIGHT + 0.01).is_none());
            assert!(flight.sample(DURATION).is_none());
        }
    }
}
