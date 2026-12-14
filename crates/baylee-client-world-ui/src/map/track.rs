//! A motion delta moves the marks in place. Only a new snapshot replaces the
//! roster, so indices live exactly as long as their nodes, like the HUD.

use baylee_client_kit::px_fixed;
use baylee_client_world::{WorldCamera, ground};
use baylee_world_client_core::WorldClient;
use baylee_world_protocol::{NpcRole, Point};
use bevy::prelude::*;

use super::ink;

#[derive(Clone, Copy)]
pub(super) struct Chart {
    pub(super) size: Vec2,
    pub(super) mini: bool,
    pixels: f32,
}

impl Chart {
    pub(super) fn travelling(factor: f32) -> Self {
        Self {
            size: Vec2::new(192., 148.) * factor,
            mini: true,
            pixels: 9. * factor,
        }
    }

    pub(super) fn region(side: f32) -> Self {
        Self {
            size: Vec2::splat(side),
            mini: false,
            pixels: side / ink::METRES,
        }
    }

    pub(super) fn terrain(self, commands: &mut Commands, plot: Entity) -> Entity {
        let length = px_fixed(ink::METRES * self.pixels);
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
    Player(usize),
    Inhabitant(usize),
    Exit(usize),
}

#[derive(Component)]
pub(super) struct Anchor {
    chart: Chart,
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
        here: Point,
        at: Point,
        pin_to_edge: bool,
    ) -> Option<UiTransform> {
        let chart = self.chart;
        let (orientation, centre) = if chart.mini {
            (camera, ground(here).xz())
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
        let offset = (ground(at).xz() - centre) * chart.pixels;
        if self.subject == Subject::Ground {
            let origin = orientation.yaw * offset;
            return Some(UiTransform {
                rotation: orientation.yaw,
                translation: Val2::px(origin.x, origin.y),
                ..default()
            });
        }
        let delta = orientation.screen(offset);
        if self.objective && chart.mini {
            // Intersect the ray with the inset frame. Clamping x and y
            // independently would send distant objectives into the corners.
            let rim = chart.size * 0.5 - Vec2::splat(chart.pixels * 1.9);
            let outside = (delta.abs() / rim).max_element();
            if outside > 1. {
                let edge = delta / outside;
                return pin_to_edge.then(|| UiTransform {
                    translation: Val2::px(edge.x, edge.y),
                    scale: Vec2::splat(1.23),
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

pub(super) fn follow(
    client: Option<Res<WorldClient>>,
    cameras: Query<&Transform, With<WorldCamera>>,
    mut anchors: Query<(&Anchor, &mut UiTransform, &mut Visibility)>,
) {
    if anchors.is_empty() {
        return;
    }
    let Some(view) = client.as_ref().and_then(|c| c.view.as_deref()) else {
        return;
    };
    let bearings = cameras
        .single()
        .map_or(Bearings::NORTH_UP, Bearings::camera);
    // All eligible patrols on the chart keep their gold marks. If they
    // are beyond its edge one pointer to the nearest opponent is enough.
    let quarry = view.quest.as_ref().and_then(|quest| quest.enemy);
    let closest = view
        .npcs
        .iter()
        .filter(|n| n.role == NpcRole::Enemy && quarry.is_none_or(|id| n.id == id))
        .min_by_key(|n| (n.at.distance_squared(view.me.at), n.id));
    for (anchor, mut transform, mut visible) in &mut anchors {
        let mut pin_to_edge = true;
        let at = match anchor.subject {
            Subject::Me => view.me.at,
            Subject::Exit(index) => {
                let Some(exit) = view.exits.get(index) else {
                    continue;
                };
                exit.at
            }
            Subject::Player(index) => {
                let Some(actor) = view.actors.get(index) else {
                    continue;
                };
                actor.at
            }
            Subject::Inhabitant(index) => {
                let Some(npc) = view.npcs.get(index) else {
                    continue;
                };
                pin_to_edge = npc.role != NpcRole::Enemy || closest.is_some_and(|n| n.id == npc.id);
                npc.at
            }
            Subject::Slope | Subject::Ground | Subject::North => Point::default(),
        };
        if let Some(pose) = anchor.pose(bearings, view.me.at, at, pin_to_edge) {
            visible.set_if_neq(Visibility::Inherited);
            transform.set_if_neq(pose);
        } else {
            visible.set_if_neq(Visibility::Hidden);
        }
    }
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
        let chart = Chart::travelling(1.);
        let here = Point { x: -40, z: 12 };
        let landmark = Point { x: 10, z: -30 };
        let offset = pose.rotation.inverse() * (ground(landmark) - ground(here));
        let expected = Vec2::new(offset.x, -offset.y) * chart.pixels;
        let actor = chart.anchor(Subject::Player(0), false);
        assert!(
            translation(actor.pose(bearings, here, landmark, true).unwrap()).distance(expected)
                < 0.001
        );
        let map = chart
            .anchor(Subject::Ground, false)
            .pose(bearings, here, Point::default(), true)
            .unwrap();
        let tilt = chart
            .anchor(Subject::Slope, false)
            .pose(bearings, here, Point::default(), true)
            .unwrap();
        let feature = map.rotation * ground(landmark).xz() * chart.pixels + translation(map);
        assert!((feature * tilt.scale).distance(expected) < 0.001);
        assert_eq!(
            translation(actor.pose(bearings, here, here, true).unwrap()),
            Vec2::ZERO
        );
    }

    #[test]
    fn an_offscreen_objective_preserves_direction_while_the_atlas_stays_north_up() {
        let chart = Chart::travelling(1.);
        let edge = chart.anchor(Subject::Exit(0), true);
        let here = Point { x: 240, z: 240 };
        let gate = Point { x: 0, z: -210 };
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
        let atlas = Chart::region(560.).anchor(Subject::Exit(0), true);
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
