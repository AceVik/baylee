//! A click in a fanned row of cards must reach the requested mesh. Only
//! queried by /state. The game itself uses Bevy's normal mesh picking.

use crate::table::{Lens, card_box};
use baylee_client_core::layout::{CARD_HEIGHT, CARD_WIDTH};
use bevy::{math::Affine3A, prelude::*};

const HALF: Vec2 = Vec2::new(CARD_WIDTH * 0.5, CARD_HEIGHT * 0.5);

pub(super) struct Quad {
    pose: Transform,
    from_world: Affine3A,
    eye: Vec3,
    pub(super) size: Vec2,
}

impl Quad {
    pub(super) fn new(lens: &Lens, eye: Vec3, pose: Transform) -> Option<Self> {
        let (_, size) = card_box(lens, &pose)?;
        if !size.is_finite() || size.min_element() < 1.0 || pose.scale.abs().min_element() < 1e-6 {
            return None;
        }
        let from_world = pose.compute_affine().inverse();
        Some(Self {
            pose,
            from_world,
            eye: from_world.transform_point3(eye),
            size,
        })
    }

    /// Intersect the segment from the camera to the proposed click with
    /// this quad in its own coordinates. Just sorting by height loses on
    /// tilted cards and the backs of a ring.
    fn covers(&self, world: Vec3) -> bool {
        let end = self.from_world.transform_point3(world);
        if self.eye.z.is_sign_positive() == end.z.is_sign_positive() {
            return false;
        }
        let t = -end.z / (self.eye.z - end.z);
        (0.0..1.0).contains(&t) && end.lerp(self.eye, t).truncate().abs().cmple(HALF).all()
    }

    pub(super) fn aim(&self, lens: &Lens, cards: &[Self], panels: &[Rect]) -> Option<Vec2> {
        const STEPS: i16 = 16;
        let visible = |unit: Vec2| {
            let world = self.pose.transform_point((unit * HALF).extend(0.0));
            let p = lens.project_world(world)?;
            if p.min_element() < 0.5
                || (lens.window() - p).min_element() < 0.5
                || panels.iter().any(|r| r.contains(p))
                || cards
                    .iter()
                    .any(|other| !std::ptr::eq(self, other) && other.covers(world))
            {
                return None;
            }
            Some(p)
        };
        if let Some(center) = visible(Vec2::ZERO) {
            return Some(center);
        }
        // Only covered centres need the search. Take the middle of the
        // longest exposed run along an axis or diagonal, staying away from
        // both edges even after the driver rounds to a physical pixel.
        let mut best = None;
        let mut longest = 0;
        for axis in [Vec2::X, Vec2::Y, Vec2::ONE, Vec2::new(1.0, -1.0)] {
            for sign in [-1.0, 1.0] {
                let step = axis * (sign / f32::from(STEPS));
                let mut run = 0;
                for i in 1..STEPS {
                    if visible(step * f32::from(i)).is_none() {
                        run = 0;
                        continue;
                    }
                    run += 1;
                    if run > longest {
                        longest = run;
                        best = visible(step * f32::from(i - run / 2));
                    }
                }
            }
        }
        best
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::table::{CARD_LIFT, CameraRig, Canvas, to_world};
    use baylee_client_core::layout::{LaneKind, TableLayout};
    use baylee_core::ids::PlayerId;

    #[test]
    fn fanned_land_is_pickable_instead_of_its_neighbour_across_scales_and_camera_moves() {
        for (physical, scale, yaw) in [
            (Vec2::new(1280.0, 720.0), 1.0, 0.0),
            (Vec2::new(1920.0, 1080.0), 1.25, 0.2),
            (Vec2::new(2560.0, 1600.0), 1.5, -0.3),
        ] {
            let canvas = Canvas::hud(physical / scale);
            let seats = [PlayerId::new(0), PlayerId::new(1)];
            let layout = TableLayout::new(&seats, canvas.aspect(), None);
            let mut rig = CameraRig::home(&layout, canvas);
            rig.yaw = yaw;
            let lens = Lens::new(rig, canvas.window);
            let center = layout.local().unwrap().lane_center(LaneKind::Lands);
            let first = Transform::from_translation(to_world(center, CARD_LIFT))
                .with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2));
            let mut next = first;
            next.translation += Vec3::new(0.3 * CARD_WIDTH, 0.001, 0.0);
            let quads =
                [first, next].map(|pose| Quad::new(&lens, rig.eye().translation, pose).unwrap());
            // The old answer points through the second land.
            assert!(quads[1].covers(first.translation));
            let pick = quads[0].aim(&lens, &quads, &[]).unwrap();
            let rounded = (pick * scale).round() / scale;
            // Independent unprojection of the driver's logical coordinates.
            let hit = lens.on_plane(rounded, first.translation.y).unwrap();
            assert!((hit.x - first.translation.x).abs() < HALF.x);
            assert!((hit.z - first.translation.z).abs() < HALF.y);
            let top = lens.on_plane(rounded, next.translation.y).unwrap();
            assert!((top.x - next.translation.x).abs() > HALF.x);
            // The top card itself still gets its own centre.
            assert_eq!(
                quads[1].aim(&lens, &quads, &[]),
                lens.project_world(next.translation)
            );
            let stack = Rect::from_center_size(pick, quads[0].size * 0.3);
            let side = quads[0].aim(&lens, &quads, &[stack]).unwrap();
            assert!(!stack.contains(side));
            assert_eq!(
                quads[0].aim(
                    &lens,
                    &quads,
                    &[Rect::from_corners(Vec2::ZERO, canvas.window)]
                ),
                None
            );
        }
    }

    /// Two lands change places, as they do when one is tapped for mana. The
    /// point read for the first while it glides lies on the second once both
    /// have arrived, so a driver has to name the card or wait.
    #[test]
    fn a_point_read_in_mid_glide_belongs_to_the_neighbour_afterwards() {
        let canvas = Canvas::hud(Vec2::new(1920.0, 1080.0));
        let seats = [PlayerId::new(0), PlayerId::new(1)];
        let layout = TableLayout::new(&seats, canvas.aspect(), None);
        let rig = CameraRig::home(&layout, canvas);
        let lens = Lens::new(rig, canvas.window);
        let center = layout.local().unwrap().lane_center(LaneKind::Lands);
        let left = Transform::from_translation(to_world(center, CARD_LIFT))
            .with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2));
        let mut right = left;
        right.translation.x += 1.2 * CARD_WIDTH;
        let quad = |pose| Quad::new(&lens, rig.eye().translation, pose).unwrap();
        let mut gliding = left;
        gliding.translation.x += 0.2 * CARD_WIDTH;
        gliding.translation.y += 0.01;
        let read = quad(gliding).aim(&lens, &[], &[]).unwrap();
        let arrived = [quad(right), quad(left)];
        // Where the line of sight meets the table, under the cards.
        let under = lens.on_plane(read, 0.0).unwrap();
        assert!(!arrived[0].covers(under), "the land that was meant is gone");
        assert!(arrived[1].covers(under), "its neighbour lies there");
    }
}
