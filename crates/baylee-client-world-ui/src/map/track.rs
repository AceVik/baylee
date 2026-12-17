//! The 3D actors move the marks every display frame. Only a new snapshot
//! replaces the roster, so indices live as long as their nodes, like the HUD.

use baylee_client_kit::px_fixed;
use baylee_client_world::{WorldCamera, WorldPositions, ground};
use baylee_world_client_core::WorldClient;
use baylee_world_protocol::{Npc, NpcRole, Point, Zone};
use bevy::prelude::*;

use super::ink;

#[derive(Clone, Copy)]
pub(super) struct Chart {
    pub(super) size: Vec2,
    pub(super) mini: bool,
    pixels: f32,
    radius: i16,
}

impl Chart {
    pub(super) fn travelling(factor: f32, radius: i16) -> Self {
        Self {
            size: Vec2::new(284., 206.) * factor,
            mini: true,
            pixels: if radius > Point::COMPACT { 6.5 } else { 9. } * factor,
            radius,
        }
    }

    pub(super) fn region(side: f32, radius: i16) -> Self {
        Self {
            size: Vec2::splat(side),
            mini: false,
            pixels: side / ink::span(radius),
            radius,
        }
    }

    pub(super) fn terrain(self, commands: &mut Commands, plot: Entity) -> Entity {
        let length = px_fixed(ink::span(self.radius) * self.pixels);
        let square = Node {
            position_type: PositionType::Absolute,
            width: length,
            height: length,
            ..default()
        };
        // Tilt the image after rotating it. Markers stay round.
        let parent = if self.mini {
            commands
                .spawn((
                    self.anchor(Subject::Slope, false),
                    square.clone(),
                    Pickable::IGNORE,
                    ChildOf(plot),
                ))
                .id()
        } else {
            plot
        };
        commands
            .spawn((
                self.anchor(Subject::Ground, false),
                square,
                Pickable::IGNORE,
                ChildOf(parent),
            ))
            .id()
    }

    pub(super) fn anchor(self, subject: Subject, objective: bool) -> Anchor {
        Anchor {
            chart: self,
            subject,
            objective,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Subject {
    Ground,
    Slope,
    North,
    Me,
    Portal,
    Waypoint,
    Player(usize),
    Inhabitant(usize),
    Exit(usize),
}

#[derive(Component)]
pub(super) struct Anchor {
    pub(super) chart: Chart,
    pub(super) subject: Subject,
    pub(super) objective: bool,
}

#[derive(Clone, Copy)]
struct Bearings {
    yaw: Rot2,
    vertical: f32,
}

impl Bearings {
    const NORTH_UP: Self = Self {
        yaw: Rot2::IDENTITY,
        vertical: 1.,
    };

    fn camera(pose: &Transform) -> Self {
        let Some(right) = pose.right().xz().try_normalize() else {
            return Self::NORTH_UP;
        };
        Self {
            yaw: Rot2::from_sin_cos(-right.y, right.x),
            vertical: pose.back().y.abs().max(0.01),
        }
    }

    fn screen(self, relative: Vec2) -> Vec2 {
        self.yaw * relative * Vec2::new(1., self.vertical)
    }
}

impl Anchor {
    fn pose(
        &self,
        camera: Bearings,
        here: Vec2,
        at: Vec2,
        pin_to_edge: bool,
    ) -> Option<UiTransform> {
        let chart = self.chart;
        let (orientation, centre) = if chart.mini {
            (camera, here)
        } else {
            (Bearings::NORTH_UP, Vec2::ZERO)
        };
        if self.subject == Subject::Slope {
            return Some(UiTransform::from_scale(Vec2::new(1., camera.vertical)));
        }
        if self.subject == Subject::North {
            let north = orientation.screen(Vec2::NEG_Y);
            return Some(UiTransform::from_rotation(Rot2::radians(
                north.x.atan2(-north.y),
            )));
        }
        let offset = (at - centre) * chart.pixels;
        if self.subject == Subject::Ground {
            let origin = orientation.yaw * offset;
            return Some(UiTransform {
                rotation: orientation.yaw,
                translation: Val2::px(origin.x, origin.y),
                ..default()
            });
        }
        let delta = orientation.screen(offset);
        let route = matches!(self.subject, Subject::Exit(_)) && chart.radius > Point::COMPACT;
        if chart.mini
            && (self.objective
                || matches!(self.subject, Subject::Portal | Subject::Waypoint)
                || route)
        {
            // Intersect the ray with the inset frame. Clamping x and y
            // independently would send distant objectives into the corners.
            let inset = if chart.radius > Point::COMPACT {
                2.6
            } else {
                1.9
            };
            let rim = chart.size * 0.5 - Vec2::splat(chart.pixels * inset);
            let outside = (delta.abs() / rim).max_element();
            if outside > 1. {
                let edge = delta / outside;
                return pin_to_edge.then(|| UiTransform {
                    translation: Val2::px(edge.x, edge.y),
                    // Grow gradually over the last few map pixels. A
                    // patrolling target can cross this rim repeatedly.
                    scale: Vec2::splat(1. + 0.23 * ((outside - 1.) * 6.).min(1.)),
                    ..default()
                });
            }
        } else if chart.mini
            && (delta.abs() + Vec2::splat(chart.pixels))
                .cmpgt(chart.size * 0.5)
                .any()
        {
            return None;
        }
        Some(UiTransform::from_translation(Val2::px(delta.x, delta.y)))
    }
}

/// A patrol can cross the distance bisector every few frames. Keep the
/// current pointer until the alternative is half a metre closer. Only the
/// existing target gets the margin, so despawns switch immediately.
fn nearest_patrol(
    npcs: &[Npc],
    here: Vec2,
    at: impl Fn(&Npc) -> Vec2,
    previous: Option<u16>,
) -> Option<u16> {
    npcs.iter()
        .filter(|npc| npc.role == NpcRole::Enemy)
        .map(|npc| {
            let distance = at(npc).distance_squared(here);
            let score = if previous == Some(npc.id) {
                (distance.sqrt() - 0.5).max(0.).powi(2)
            } else {
                distance
            };
            (score, npc.id)
        })
        .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)))
        .map(|(_, id)| id)
}

pub(super) fn follow(
    client: Option<Res<WorldClient>>,
    positions: WorldPositions,
    cameras: Query<&Transform, With<WorldCamera>>,
    mut anchors: Query<(&Anchor, &mut UiTransform, &mut Visibility)>,
    mut previous: Local<Option<(Zone, u16)>>,
) {
    if anchors.is_empty() {
        *previous = None;
        return;
    }
    let Some(view) = client.as_ref().and_then(|c| c.view.as_deref()) else {
        *previous = None;
        return;
    };
    let bearings = cameras
        .single()
        .map_or(Bearings::NORTH_UP, Bearings::camera);
    // Sample the very same pose used for the scene, once the actor systems
    // have advanced this frame. Keep the snapshot as a fallback for the
    // frame a new region or actor arrives before its model.
    let here = positions.hero().unwrap_or_else(|| ground(view.me.at)).xz();
    let inhabitant = |npc: &Npc| {
        positions
            .resident(npc.id)
            .unwrap_or_else(|| ground(npc.at))
            .xz()
    };
    // Only an open hunt needs the extra search. A named foe, a route
    // or a normal conversation already has a unique objective pin.
    let mut closest = None;
    for (anchor, mut transform, mut visible) in &mut anchors {
        let mut pin_to_edge = true;
        let at = match anchor.subject {
            Subject::Me => here,
            Subject::Waypoint => ground(view.waypoint()).xz(),
            Subject::Portal => {
                let Some(place) = view.me.portal else {
                    visible.set_if_neq(Visibility::Hidden);
                    continue;
                };
                ground(place.town).xz()
            }
            Subject::Exit(index) => {
                let Some(exit) = view.exits.get(index) else {
                    continue;
                };
                ground(exit.trail_end()).xz()
            }
            Subject::Player(index) => {
                let Some(actor) = view.actors.get(index) else {
                    continue;
                };
                positions
                    .guest(actor.id)
                    .unwrap_or_else(|| ground(actor.at))
                    .xz()
            }
            Subject::Inhabitant(index) => {
                let Some(npc) = view.npcs.get(index) else {
                    continue;
                };
                if anchor.chart.mini
                    && anchor.objective
                    && npc.role == NpcRole::Enemy
                    && view.quest.as_ref().is_some_and(|q| q.enemy.is_none())
                {
                    let chosen = closest.get_or_insert_with(|| {
                        let last = previous
                            .filter(|(zone, _)| *zone == view.me.zone)
                            .map(|(_, id)| id);
                        nearest_patrol(&view.npcs, here, inhabitant, last).unwrap_or(npc.id)
                    });
                    pin_to_edge = *chosen == npc.id;
                }
                inhabitant(npc)
            }
            Subject::Slope | Subject::Ground | Subject::North => Vec2::ZERO,
        };
        if let Some(pose) = anchor.pose(bearings, here, at, pin_to_edge) {
            visible.set_if_neq(Visibility::Inherited);
            transform.set_if_neq(pose);
        } else {
            visible.set_if_neq(Visibility::Hidden);
        }
    }
    *previous = closest.map(|id| (view.me.zone, id));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn translation(pose: UiTransform) -> Vec2 {
        let Val2 {
            x: Val::Px(x),
            y: Val::Px(y),
        } = pose.translation
        else {
            panic!("expected display coordinates");
        };
        Vec2::new(x, y)
    }

    #[test]
    fn travelling_chart_and_markers_match_the_orthographic_camera() {
        let pose = Transform::from_xyz(8.7, 19.5, 20.).looking_at(Vec3::ZERO, Vec3::Y);
        let bearings = Bearings::camera(&pose);
        let chart = Chart::travelling(1., Point::COMPACT);
        let here = Vec2::new(-4.023, 1.283);
        let landmark = Vec2::new(1.055, -3.012);
        let relative = landmark - here;
        let offset = pose.rotation.inverse() * Vec3::new(relative.x, 0., relative.y);
        let expected = Vec2::new(offset.x, -offset.y) * chart.pixels;
        let actor = chart.anchor(Subject::Player(0), false);
        assert!(
            translation(actor.pose(bearings, here, landmark, true).unwrap()).distance(expected)
                < 0.001
        );
        let map = chart
            .anchor(Subject::Ground, false)
            .pose(bearings, here, Vec2::ZERO, true)
            .unwrap();
        let tilt = chart
            .anchor(Subject::Slope, false)
            .pose(bearings, here, Vec2::ZERO, true)
            .unwrap();
        let feature = map.rotation * landmark * chart.pixels + translation(map);
        assert!((feature * tilt.scale).distance(expected) < 0.001);
        assert_eq!(
            translation(actor.pose(bearings, here, here, true).unwrap()),
            Vec2::ZERO
        );
    }

    #[test]
    fn both_charts_track_subpixel_motion_without_shifting_the_centre() {
        let camera = Bearings::NORTH_UP;
        let start = Vec2::new(1.22, 1.77);
        let goal = Vec2::new(2., 2.);
        let step = Vec2::new(0.012, -0.003);
        for chart in [
            Chart::travelling(1., 240),
            Chart::region(560., 240),
            Chart::travelling(1., 480),
            Chart::region(560., 480),
        ] {
            let pin = |subject, here, at| {
                let anchor = chart.anchor(subject, false);
                translation(anchor.pose(camera, here, at, true).unwrap())
            };
            let travelled = step * chart.pixels;
            let hero = |here| pin(Subject::Me, here, here);
            let npc = |here| pin(Subject::Inhabitant(0), here, goal);
            let ground = |here| pin(Subject::Ground, here, Vec2::ZERO);
            let displacement = |at: &dyn Fn(Vec2) -> Vec2| at(start + step) - at(start);
            if chart.mini {
                assert_eq!(displacement(&hero), Vec2::ZERO);
                assert!(displacement(&ground).distance(-travelled) < 1e-5);
                assert!(displacement(&npc).distance(-travelled) < 1e-5);
            } else {
                assert_eq!(displacement(&ground), Vec2::ZERO);
                assert_eq!(displacement(&npc), Vec2::ZERO);
                assert!(displacement(&hero).distance(travelled) < 1e-5);
            }
        }
    }

    #[test]
    fn a_wilderness_gate_stays_on_the_rim_and_the_atlas_matches_the_pack() {
        let camera = Bearings::NORTH_UP;
        let gate = Vec2::new(45., 0.);
        let pin = |chart: Chart, at: Vec2| {
            chart
                .anchor(Subject::Exit(0), false)
                .pose(camera, Vec2::ZERO, at, true)
                .map(translation)
        };
        let region = Chart::region(560., Point::LIMIT);
        let old = Chart::region(560., Point::COMPACT);
        assert_eq!(pin(region, gate), Some(Vec2::new(225., 0.)));
        assert_eq!(pin(region, gate * 2. / 5.), pin(old, gate / 5.));
        let chart = Chart::travelling(1., Point::LIMIT);
        let east = pin(chart, gate).unwrap();
        assert!(east.x < chart.size.x / 2. && east.x > chart.size.x * 0.4);
        assert!(pin(Chart::travelling(1., Point::COMPACT), gate).is_none());
    }

    #[test]
    fn an_offscreen_objective_preserves_direction_while_the_atlas_stays_north_up() {
        let chart = Chart::travelling(1., Point::COMPACT);
        let edge = chart.anchor(Subject::Exit(0), true);
        let here = Vec2::new(24., 24.);
        let gate = Vec2::new(0., -21.);
        let marker = edge.pose(Bearings::NORTH_UP, here, gate, true).unwrap();
        assert!(marker.scale.x > 1.);
        assert!(edge.pose(Bearings::NORTH_UP, here, gate, false).is_none());
        let position = translation(marker);
        assert!(position.x.abs() < chart.size.x / 2.);
        assert!(position.y.abs() < chart.size.y / 2.);
        assert!(
            position
                .normalize()
                .distance(Vec2::new(-24., -45.).normalize())
                < 0.001
        );
        let atlas = Chart::region(560., 240).anchor(Subject::Exit(0), true);
        let rotated = Bearings {
            yaw: Rot2::degrees(90.),
            vertical: 0.5,
        };
        assert_eq!(
            translation(atlas.pose(rotated, here, gate, true).unwrap()),
            Vec2::new(0., -210.)
        );
    }
}
