//! Pointer picks are player intent only. The server owns the path, arrival
//! and interaction. A route lives on the zone's marker and dies with it.

use baylee_world_client_core::WorldClient;
use baylee_world_protocol::{Command as Intent, Point, Snapshot, near};
use bevy::{
    ecs::system::SystemParam,
    input::mouse::{MouseScrollUnit, MouseWheel},
    light::NotShadowCaster,
    prelude::*,
    window::PrimaryWindow,
};

use super::{
    Stage, View, WorldCamera,
    actors::{Label, Person, ground},
    camera,
};

const FOLLOW_INTERVAL: f64 = 0.1;
const TIMEOUT: f64 = 15.0;

#[derive(Default, Component)]
pub(super) struct Route {
    follow: Option<Person>,
    last: Option<Point>,
    dragging: bool,
    next: f64,
    until: f64,
}

pub(super) fn marker(
    commands: &mut Commands,
    root: Entity,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    commands.spawn((
        ChildOf(root),
        Route::default(),
        Visibility::Hidden,
        Mesh3d(meshes.add(Annulus::new(0.275, 0.36))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb_u8(115, 255, 222),
            unlit: true,
            ..default()
        })),
        Transform::from_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)),
        NotShadowCaster,
        Pickable::IGNORE,
    ));
}

#[derive(SystemParam)]
pub(super) struct Pointer<'w, 's> {
    window: Query<'w, 's, &'static Window, With<PrimaryWindow>>,
    camera: Query<'w, 's, (&'static Camera, &'static GlobalTransform), With<WorldCamera>>,
    actors: Query<'w, 's, (&'static Person, &'static Transform), Without<Route>>,
    labels: Query<
        'w,
        's,
        (
            &'static Label,
            &'static ComputedNode,
            &'static UiGlobalTransform,
            &'static InheritedVisibility,
        ),
    >,
    mouse: Res<'w, ButtonInput<MouseButton>>,
    wheel: MessageReader<'w, 's, MouseWheel>,
}

fn coordinate(metres: f32) -> i16 {
    // At zone edges a held pointer can run off the map. Stop at the boundary.
    (metres * 10.0).round().clamp(-240.0, 240.0) as i16
}

fn tile(p: Vec3) -> Point {
    Point {
        x: coordinate(p.x),
        z: coordinate(p.z),
    }
}

impl Pointer<'_, '_> {
    fn scroll(&mut self) -> f32 {
        self.wheel
            .read()
            .map(|event| match event.unit {
                MouseScrollUnit::Line => event.y,
                MouseScrollUnit::Pixel => event.y / 72.0,
            })
            .sum()
    }

    fn pick(
        &self,
        cursor: Vec2,
        scale: f32,
        world: &Snapshot,
        click: bool,
    ) -> Option<(Point, Option<Person>)> {
        let (camera, pose) = self.camera.single().ok()?;
        let ray = camera.viewport_to_world(pose, cursor).ok()?;
        let contact =
            ray.get_point(ray.intersect_plane(Vec3::ZERO, InfinitePlane3d::new(Vec3::Y))?);
        if click {
            // Hit the rendered silhouettes and labels, then resolve their IDs
            // against the latest authoritative positions, including patrols.
            let name = self
                .labels
                .iter()
                .find_map(|(label, node, transform, visible)| {
                    if visible.get() && node.contains_point(*transform, cursor * scale) {
                        self.actors.get(label.0).ok().map(|(person, _)| *person)
                    } else {
                        None
                    }
                });
            let actor = name.or_else(|| {
                self.actors
                    .iter()
                    .filter(|(who, _)| **who != Person::Me)
                    .filter_map(|(who, t)| {
                        let head = t.translation + Vec3::Y * 1.65;
                        let foot = t.translation + Vec3::Y * 0.27;
                        let a = camera.world_to_viewport(pose, head).ok()?;
                        let b = camera.world_to_viewport(pose, foot).ok()?;
                        let edge = Vec2::new(a.x, cursor.y.clamp(a.y.min(b.y), a.y.max(b.y)));
                        let d = cursor.distance(edge);
                        (d < (0.46 * a.distance(b)).max(12.0)).then_some((d, *who))
                    })
                    .min_by(|a, b| a.0.total_cmp(&b.0))
                    .map(|(_, who)| who)
            });
            if let Some(person) = actor
                && let Some(at) = person.at(world)
            {
                return Some((at, Some(person)));
            }
        }
        let exit = ground(world.exit);
        // Select the tall portal above its floor, without warping automatically.
        let at = if click
            && ray
                .direction
                .cross(exit + Vec3::Y * 1.45 - ray.origin)
                .length()
                < 2.2
        {
            world.exit
        } else {
            tile(contact)
        };
        Some((at, None))
    }
}

impl Route {
    fn step(
        &mut self,
        world: &Snapshot,
        now: f64,
        click: bool,
        pick: Option<(Point, Option<Person>)>,
    ) -> Vec<Intent> {
        let mut intents = Vec::new();
        if let Some((at, who)) = pick {
            if click {
                self.follow = who;
                self.dragging = who.is_none();
                self.last = None;
            }
            self.until = now + TIMEOUT;
            if self.follow.is_none() && self.last != Some(at) {
                self.last = Some(at);
                intents.push(Intent::Move(at));
            }
        }
        if now >= self.until {
            *self = Self::default();
        } else if let Some(person) = self.follow {
            let Some(at) = person.at(world) else {
                *self = Self::default();
                return intents;
            };
            if near(world.me.at, at) {
                // A direct approach aims at the actor. Stop within speaking
                // distance to avoid walking through them while the panel opens.
                if self.last.is_some() {
                    intents.push(Intent::Move(world.me.at));
                }
                if let Person::Inhabitant(id) = person {
                    intents.push(Intent::Talk(id));
                }
                *self = Self::default();
            } else if self.last.is_none() || (now >= self.next && self.last != Some(at)) {
                self.last = Some(at);
                intents.push(Intent::Move(at));
            }
        }
        if !intents.is_empty() || pick.is_some() {
            self.next = now + FOLLOW_INTERVAL;
        }
        intents
    }
}

pub(super) fn navigate(
    mut pointer: Pointer,
    mut stage: ResMut<Stage>,
    client: Option<ResMut<WorldClient>>,
    time: Res<Time>,
    mut markers: Query<(&mut Route, &mut Visibility, &mut Transform)>,
) {
    let scroll = pointer.scroll();
    let (Some(mut client), Ok((mut route, mut visible, mut pose))) = (client, markers.single_mut())
    else {
        return;
    };
    let Some(world) = client
        .view
        .as_ref()
        .filter(|view| stage.view == View::Explore(view.me.zone, view.exit))
    else {
        return;
    };
    let Ok(window) = pointer.window.single() else {
        return;
    };
    if client.blocked || client.exit || client.dialogue.is_some() || world.paused || world.battling
    {
        *route = Route::default();
        visible.set_if_neq(Visibility::Hidden);
        return;
    }
    if scroll != 0.0 {
        stage.requested_zoom =
            (stage.requested_zoom * (-0.095 * scroll).exp()).clamp(camera::NEAR, camera::FAR);
    }
    let now = time.elapsed_secs_f64();
    let click = pointer.mouse.just_pressed(MouseButton::Left);
    if !window.focused || !pointer.mouse.pressed(MouseButton::Left) {
        route.dragging = false;
    }
    let pick = if click || (route.dragging && now >= route.next) {
        window
            .cursor_position()
            .and_then(|pos| pointer.pick(pos, window.scale_factor(), world, click))
    } else {
        None
    };
    let intents = route.step(world, now, click, pick);
    if let Some(at) = route
        .last
        .filter(|at| world.me.at.distance_squared(*at) > 5)
    {
        pose.translation = ground(at) + Vec3::Y * 0.053;
        visible.set_if_neq(Visibility::Visible);
    } else {
        visible.set_if_neq(Visibility::Hidden);
    }
    for intent in intents {
        client.send(intent);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::snapshot;
    use baylee_world_protocol::Zone;

    #[test]
    fn protocol_positions_and_clicks_match_even_at_map_edges() {
        for x in -240..=240 {
            let p = Point { x, z: -x };
            assert_eq!(tile(ground(p)), p);
        }
        assert_eq!(tile(Vec3::new(31.0, 0.0, -29.0)), Point { x: 240, z: -240 });
    }

    #[test]
    fn picking_a_distant_merchant_waits_for_confirmed_arrival_then_talks_once() {
        let mut view = snapshot(Zone::Town);
        let mut route = Route::default();
        let vendor = view.npcs.iter().find(|npc| !npc.offers.is_empty()).unwrap();
        let id = vendor.id;
        let destination = vendor.at;
        let click = Some((destination, Some(Person::Inhabitant(id))));
        assert_eq!(
            route.step(&view, 0.0, true, click),
            vec![Intent::Move(destination)]
        );
        assert!(route.step(&view, 0.5, false, None).is_empty());
        view.me.at = Point {
            x: destination.x,
            z: destination.z + 17,
        };
        assert_eq!(
            route.step(&view, 1.0, false, None),
            vec![Intent::Move(view.me.at), Intent::Talk(id)]
        );
        assert!(route.step(&view, 1.1, false, None).is_empty());
        assert_eq!(route.step(&view, 1.2, true, click), vec![Intent::Talk(id)]);
    }

    #[test]
    fn retargeting_removal_and_timeout_all_cancel_pending_speech() {
        let view = snapshot(Zone::Town);
        let vendor = view.npcs.iter().find(|npc| !npc.offers.is_empty()).unwrap();
        let click = Some((vendor.at, Some(Person::Inhabitant(vendor.id))));
        let mut route = Route::default();
        route.step(&view, 0.0, true, click);
        route.step(&view, 0.1, true, Some((view.exit, None)));
        assert!(route.follow.is_none());
        route.step(&view, 0.2, true, click);
        assert!(route.step(&view, 1.0 + TIMEOUT, false, None).is_empty());
        assert!(route.follow.is_none());
        route.step(&view, 2.0 + TIMEOUT, true, click);
        let mut removed = view.clone();
        removed.npcs.clear();
        assert!(route.step(&removed, 3.0 + TIMEOUT, false, None).is_empty());
        assert!(route.follow.is_none());
    }
}
