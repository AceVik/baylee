//! A motion delta moves the marks in place. Only a new snapshot replaces the
//! roster, so indices live exactly as long as their nodes, like the HUD.

use baylee_client_kit::px_fixed;
use baylee_client_world::{WorldCamera, ground};
use baylee_world_client_core::WorldClient;
use baylee_world_protocol::Point;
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
    Exit,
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
    fn pose(&self, camera: Bearings, here: Point, at: Point) -> UiTransform {
        let chart = self.chart;
        let (orientation, centre) = if chart.mini {
            (camera, ground(here).xz())
        } else {
            (Bearings::NORTH_UP, Vec2::ZERO)
        };
        if self.subject == Subject::Slope {
            return UiTransform::from_scale(Vec2::new(1., camera.vertical));
        }
        if self.subject == Subject::North {
            let north = orientation.screen(Vec2::NEG_Y);
            return UiTransform::from_rotation(Rot2::radians(north.x.atan2(-north.y)));
        }
        let offset = (ground(at).xz() - centre) * chart.pixels;
        if self.subject == Subject::Ground {
            let origin = orientation.yaw * offset;
            return UiTransform {
                rotation: orientation.yaw,
                translation: Val2::px(origin.x, origin.y),
                ..default()
            };
        }
        let mut delta = orientation.screen(offset);
        if self.objective && chart.mini {
            // Intersect the ray with the inset frame. Clamping x and y
            // independently would send distant objectives into the corners.
            let rim = chart.size * 0.5 - Vec2::splat(chart.pixels * 1.6);
            delta /= (delta.abs() / rim).max_element().max(1.);
        }
        UiTransform::from_translation(Val2::px(delta.x, delta.y))
    }
}

pub(super) fn follow(
    client: Option<Res<WorldClient>>,
    cameras: Query<&Transform, With<WorldCamera>>,
    mut anchors: Query<(&Anchor, &mut UiTransform)>,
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
    for (anchor, mut transform) in &mut anchors {
        let at = match anchor.subject {
            Subject::Me => view.me.at,
            Subject::Exit => view.exit,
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
                npc.at
            }
            Subject::Slope | Subject::Ground | Subject::North => Point::default(),
        };
        transform.set_if_neq(anchor.pose(bearings, view.me.at, at));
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
        assert!(translation(actor.pose(bearings, here, landmark)).distance(expected) < 0.001);
        let map = chart
            .anchor(Subject::Ground, false)
            .pose(bearings, here, Point::default());
        let tilt = chart
            .anchor(Subject::Slope, false)
            .pose(bearings, here, Point::default());
        let feature = map.rotation * ground(landmark).xz() * chart.pixels + translation(map);
        assert!((feature * tilt.scale).distance(expected) < 0.001);
        assert_eq!(translation(actor.pose(bearings, here, here)), Vec2::ZERO);
    }

    #[test]
    fn an_offscreen_objective_preserves_direction_while_the_atlas_stays_north_up() {
        let chart = Chart::travelling(1.);
        let edge = chart.anchor(Subject::Exit, true);
        let here = Point { x: 240, z: 240 };
        let gate = Point { x: 0, z: -210 };
        let position = translation(edge.pose(Bearings::NORTH_UP, here, gate));
        assert!(position.x.abs() < chart.size.x / 2.);
        assert!(position.y.abs() < chart.size.y / 2.);
        assert!(
            position
                .normalize()
                .distance(Vec2::new(-24., -45.).normalize())
                < 0.001
        );
        let atlas = Chart::region(560.).anchor(Subject::Exit, true);
        let rotated = Bearings {
            yaw: Rot2::degrees(90.),
            vertical: 0.5,
        };
        assert_eq!(
            translation(atlas.pose(rotated, here, gate)),
            Vec2::new(0., -210.)
        );
    }
}
