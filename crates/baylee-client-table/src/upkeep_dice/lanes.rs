//! Reserve both trajectories in HUD coordinates before unprojecting the throw.
//! Changing the radius on approach would make the dice swell between impacts.
use crate::hud::seatbar::attached;
use bevy::prelude::*;

/// How far each die's lane is from the middle, in radii.
pub(super) const LANE: f32 = 1.67;

// Bounds of the full throw, including the foremost tips in perspective.
// Leave the middle open for the turn number. Measured in projected radii.
fn lane(side: f32, at: Vec2, r: f32) -> [Vec2; 4] {
    [
        Vec2::new(0.68, -2.60),
        Vec2::new(5.10, -2.60),
        Vec2::new(5.10, 3.80),
        Vec2::new(0.68, 3.80),
    ]
    .map(|p| at + p * Vec2::new(side, 1.) * r)
}

pub(super) fn fit(size: Vec2, hand: f32, panels: &[[Vec2; 4]]) -> (Vec2, f32) {
    let radius = (size.y * 0.071).min(size.x * 0.038);
    let at = size * Vec2::new(0.5, 0.445);
    for factor in [1., 0.92, 0.82, 0.70, 0.58, 0.46] {
        let r = radius * factor;
        for shift in [0., -0.75, 0.75, -1.6, 1.6, -2.8, 2.8] {
            let center = at + Vec2::Y * (shift * radius);
            if [-1., 1.].into_iter().all(|side| {
                let quad = lane(side, center, r);
                attached::clear_of_the_hud(&quad, size, hand)
                    && panels.iter().all(|p| !attached::overlaps(p, &quad))
            }) {
                return (center, r);
            }
        }
    }
    (at, radius * 0.46)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        dice::flight::Place,
        table,
        upkeep_dice::{demo, way},
    };
    use baylee_dice::{
        Shape, Solid,
        throw::{Body, DURATION},
    };

    #[test]
    fn fit_keeps_the_entire_throw_off_nameplates_and_phase_tracks() {
        let size = Vec2::new(1920., 1080.);
        let panels = [
            (164., 446., 250., 44.),
            (202., 290., 410., 48.),
            (1485., 292., 238., 48.),
            (1312., 439., 443., 55.),
            (930., 368., 60., 48.),
        ]
        .map(|(x, y, w, h)| attached::drawn_quad(Vec2::new(x, y), Vec2::new(w, h), 0., 1.));
        for inset in [0., 40., 80.] {
            let mut shifted = panels;
            for panel in &mut shifted[..4] {
                let offset = Vec2::X * (size.x * 0.5 - panel[0].x).signum() * inset;
                *panel = panel.map(|v| v + offset);
            }
            let (at, radius) = fit(size, 915., &shifted);
            for side in [-1., 1.] {
                let swept = lane(side, at, radius);
                assert!(shifted.iter().all(|p| !attached::overlaps(&swept, p)));
            }
        }
    }

    #[test]
    fn projected_tips_stay_inside_the_reserved_lanes() {
        for (width, height, yaw) in [(1920., 1080., 0.), (1280., 960., 0.44), (2560., 1080., 2.8)] {
            let size = Vec2::new(width, height);
            let lens = table::Lens::new(table::CameraRig { yaw, ..default() }, size);
            let heading = Quat::from_rotation_y(yaw);
            let (at, pixels) = fit(size, height - 157., &[]);
            let plane = table::CARD_LIFT + 0.035;
            let origin = lens.on_plane(at, plane).unwrap();
            let radius = origin.distance(lens.on_plane(at + Vec2::X * pixels, plane).unwrap());
            let body = Body::new(Solid::new(Shape::D8), 0.052);
            let place = Place {
                origin,
                radius,
                heading,
            };
            for variant in 0..32 {
                for (side, sign) in [-1., 1.].into_iter().enumerate() {
                    let path = way(&body, side, demo(variant)[side], variant);
                    let bounds = lane(sign, at, pixels);
                    let rect = Rect::from_corners(bounds[0], bounds[2]);
                    for f in 0..=120_u16 {
                        let seconds = DURATION * f32::from(f) / 120.;
                        // It grows in, as `Flight::scale` has it.
                        let t = (seconds / 0.115).min(1.);
                        let scale = t * t * (3. - 2. * t);
                        let pose = path.at(&body, seconds);
                        let center =
                            pose.position.with_y(pose.position.y * scale) + Vec3::X * (sign * LANE);
                        for tip in &body.solid().corners {
                            let vertex = center + pose.rotation * *tip * scale;
                            let p = lens
                                .project_world(place.origin + heading * vertex * place.radius)
                                .unwrap();
                            assert!(
                                rect.contains(p),
                                "{p:?} outside {rect:?}, {variant} frame {f}"
                            );
                        }
                    }
                }
            }
        }
    }
}
