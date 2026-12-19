//! Reserve both trajectories in HUD coordinates before unprojecting the throw.
//! Changing the radius on approach would make the dice swell between impacts.
use crate::{
    Duel,
    hud::{self, seatbar::attached},
    table,
};
use bevy::{ecs::system::SystemParam, prelude::*, window::PrimaryWindow};

#[derive(SystemParam)]
pub(super) struct Stage<'w, 's> {
    window: Single<'w, 's, &'static Window, With<PrimaryWindow>>,
    ui: Option<Res<'w, UiScale>>,
    duel: Res<'w, Duel>,
    shown: Res<'w, table::ShownRig>,
    panels: Query<
        'w,
        's,
        (
            &'static attached::Panel,
            &'static Node,
            &'static UiTransform,
        ),
    >,
}

impl Stage<'_, '_> {
    pub(super) fn placement(&self) -> Option<(Vec3, f32, Quat)> {
        let rig = self.shown.rig()?;
        let size = hud::scale::space(&self.window, self.ui.as_deref());
        let lens = table::Lens::new(rig, size);
        let hand = attached::hand_top(&self.duel, &lens);
        // Read the same layout that place_seat_bars just wrote, including the
        // text-size step and the actual rotation of the phase tracks.
        let panels = self
            .panels
            .iter()
            .filter_map(|(panel, node, turn)| {
                let (Val::Px(x), Val::Px(y)) = (node.left, node.top) else {
                    return None;
                };
                (node.display != Display::None).then(|| {
                    attached::drawn_quad(
                        Vec2::new(x, y),
                        panel.size(),
                        turn.rotation.as_radians(),
                        turn.scale.x,
                    )
                })
            })
            .collect::<Vec<_>>();
        let (at, pixels) = fit(size, hand, &panels);
        let plane = table::CARD_LIFT + 0.035;
        let origin = lens.on_plane(at, plane)?;
        let radius = origin.distance(lens.on_plane(at + Vec2::X * pixels, plane)?);
        Some((origin, radius, Quat::from_rotation_y(rig.yaw)))
    }
}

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

fn fit(size: Vec2, hand: f32, panels: &[[Vec2; 4]]) -> (Vec2, f32) {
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
    use crate::upkeep_dice::{Roll, motion};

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
            for variant in 0..32 {
                let mut roll = Roll::demo(variant);
                for (side, sign) in [-1., 1.].into_iter().enumerate() {
                    let target = Quat::from_rotation_y(sign * 0.095) * roll.faces[side].seated();
                    let bounds = lane(sign, at, pixels);
                    let rect = Rect::from_corners(bounds[0], bounds[2]);
                    for f in 0..=120_u16 {
                        roll.seconds = motion::DURATION * f32::from(f) / 120.;
                        let pose = motion::sample(side, variant, target, roll.seconds);
                        let scale = roll.scale(false);
                        let center = pose.position.with_y(pose.position.y * scale)
                            + Vec3::X * (sign * motion::LANE);
                        for tip in [
                            Vec3::X,
                            Vec3::Y,
                            Vec3::Z,
                            Vec3::NEG_X,
                            Vec3::NEG_Y,
                            Vec3::NEG_Z,
                        ] {
                            let vertex = center + pose.rotation * tip * scale;
                            let p = lens
                                .project_world(origin + heading * vertex * radius)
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
