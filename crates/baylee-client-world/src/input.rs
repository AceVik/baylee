//! Pointer picks are player intent only. The server owns the path, arrival
//! and interaction. A route lives on the zone's marker and dies with it.

use baylee_world_client_core::{AtlasTrip, WorldClient};
use baylee_world_protocol::{Command as Intent, NpcRole, Point, REACH, Snapshot, Zone};
use bevy::{
    ecs::system::SystemParam,
    input::mouse::{MouseScrollUnit, MouseWheel},
    light::NotShadowCaster,
    prelude::*,
    window::PrimaryWindow,
};
use uuid::Uuid;

use super::{
    Stage, View, WorldCamera,
    actors::{Label, Person, ground},
    avatar::Avatar,
    camera,
    scene::{arena::Battlefields, trails},
};

mod collect;
pub(super) mod follow;
mod keyboard;
mod mark;
mod portal;
use keyboard::Drive;

// Sample the pointer every display frame. Leave half the gateway's sustained
// player budget for interactions, chat and the rest of the interface.
const FOLLOW_INTERVAL: f64 = 1.0 / 15.0;
const HOLD_DELAY: f64 = 0.16;
const TIMEOUT: f64 = 15.0;

#[derive(Default, Component)]
pub(super) struct Route {
    follow: Option<Person>,
    pickup: Option<Uuid>,
    portal: Option<AtlasTrip>,
    last: Option<Point>,
    pending: Option<Point>,
    pressed: Option<(Vec2, f64)>,
    next: f64,
    until: f64,
    turn_until: f64,
    previous: Option<Point>,
    marker_until: f64,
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
        Drive::default(),
        Visibility::Hidden,
        Mesh3d(meshes.add(mark::mesh())),
        MeshMaterial3d(materials.add(StandardMaterial {
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            ..default()
        })),
        Transform::default(),
        NotShadowCaster,
        Pickable::IGNORE,
    ));
}

#[derive(SystemParam)]
pub(super) struct Pointer<'w, 's> {
    window: Query<'w, 's, &'static Window, With<PrimaryWindow>>,
    camera: Query<'w, 's, (&'static Camera, &'static GlobalTransform), With<WorldCamera>>,
    actors: Query<'w, 's, (&'static Person, &'static Transform, &'static Avatar), Without<Route>>,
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
    battlefields: Option<Res<'w, Battlefields>>,
    mouse: Res<'w, ButtonInput<MouseButton>>,
    keys: Option<Res<'w, ButtonInput<KeyCode>>>,
    #[cfg(all(feature = "dev-control", not(target_arch = "wasm32")))]
    passive: Option<Res<'w, super::PassiveInput>>,
    wheel: MessageReader<'w, 's, MouseWheel>,
}

fn coordinate(metres: f32, radius: i16) -> i16 {
    // At zone edges a held pointer can run off the map. Stop at the boundary.
    (metres * 10.0)
        .round()
        .clamp(-f32::from(radius), f32::from(radius)) as i16
}

fn tile(p: Vec3, radius: i16) -> Point {
    Point {
        x: coordinate(p.x, radius),
        z: coordinate(p.z, radius),
    }
}

// Only a tap on a vortex opens the atlas. Dragging still aims at the ground.
fn portal(ray: Ray3d, world: &Snapshot) -> Option<Point> {
    let at = world.waypoint();
    let centre = ground(at) + Vec3::Y - ray.origin;
    let distance = ray.direction.cross(centre).length_squared();
    (distance < 0.96 * 0.96 && ray.direction.dot(centre) > 0.0).then_some(at)
}

fn signpost(ray: Ray3d, world: &Snapshot) -> Option<Zone> {
    world
        .exits
        .iter()
        .flat_map(|gate| trails::posts(gate, world.waypoint()).map(move |post| (gate, post)))
        .filter_map(|(gate, post)| {
            let centre = post.translation + Vec3::Y * 1.36 - ray.origin;
            let distance = ray.direction.cross(centre).length_squared();
            (distance < 0.67 * 0.67 && ray.direction.dot(centre) > 0.0)
                .then_some((distance, gate.to))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, zone)| zone)
}

// A ground tap can round to the exact tile of a sign or waypoint.
// Only an actual hit on its geometry may start a trip or open the map.
#[derive(Clone, Copy)]
enum Pick {
    Walk(Point, Option<Person>),
    Waypoint,
    Trail(Zone),
}

impl Pick {
    fn walk(self) -> Option<(Point, Option<Person>)> {
        match self {
            Self::Walk(at, person) => Some((at, person)),
            _ => None,
        }
    }
}

impl Pointer<'_, '_> {
    fn primary(&self) -> Option<(&Window, bool)> {
        let window = self.window.single().ok()?;
        let focused = window.focused;
        #[cfg(all(feature = "dev-control", not(target_arch = "wasm32")))]
        let focused = focused || self.passive.is_some();
        Some((window, focused))
    }

    fn scroll(&mut self) -> f32 {
        self.wheel
            .read()
            .map(|event| match event.unit {
                MouseScrollUnit::Line => event.y,
                MouseScrollUnit::Pixel => event.y / 72.0,
            })
            .sum()
    }

    fn watch(&self, cursor: Vec2, person: Option<Person>) -> Option<Uuid> {
        let fields = self.battlefields.as_deref()?;
        if let Some(person) = person {
            return fields.participant(person);
        }
        let (camera, pose) = self.camera.single().ok()?;
        fields.beneath(camera.viewport_to_world(pose, cursor).ok()?)
    }

    fn pick(&self, cursor: Vec2, scale: f32, world: &Snapshot, click: bool) -> Option<Pick> {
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
                        self.actors.get(label.0).ok().map(|(person, ..)| *person)
                    } else {
                        None
                    }
                });
            let actor = name.or_else(|| {
                self.actors
                    .iter()
                    .filter(|(who, ..)| **who != Person::Me)
                    .filter_map(|(who, t, avatar)| {
                        let head = t.translation + Vec3::Y * (avatar.label_height() - 0.57);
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
                return Some(Pick::Walk(at, Some(person)));
            }
            if portal(ray, world).is_some() {
                return Some(Pick::Waypoint);
            }
            if let Some(to) = signpost(ray, world) {
                return Some(Pick::Trail(to));
            }
        }
        // Steering back onto the rendered hero brakes at the confirmed
        // position. Otherwise interpolation lag repeatedly reverses a walk.
        if !click
            && self.actors.iter().any(|(who, pose, _)| {
                *who == Person::Me && pose.translation.distance_squared(contact) < 0.36 * 0.36
            })
        {
            return Some(Pick::Walk(world.me.at, None));
        }
        Some(Pick::Walk(
            tile(contact, world.routes.radius(world.me.zone)),
            None,
        ))
    }
}

impl Route {
    /// Begin turning while waiting for the worker. Translation and gait wait
    /// for the first approved segment, including any detour.
    pub(super) fn preview(&self, now: f64) -> Option<Point> {
        self.pending.or(self.last).filter(|_| now < self.turn_until)
    }

    // Hover may pause an approach, but the HUD must never replay a
    // steering sample on release. A click or new command cancels it.
    fn suspend(&mut self, cancel: bool) {
        if cancel {
            *self = Self::default();
        } else {
            self.pressed = None;
            self.pending = None;
        }
    }

    fn steering(&self, cursor: Vec2, now: f64) -> bool {
        self.pressed.is_some_and(|(start, since)| {
            now - since >= HOLD_DELAY || cursor.distance_squared(start) >= 25.0
        })
    }

    fn select_guest(
        &mut self,
        client: &mut WorldClient,
        visible: &mut Visibility,
        id: Uuid,
        at: Point,
    ) {
        let moving = self.last.is_some_and(|last| last != at);
        self.suspend(true);
        *visible = Visibility::Hidden;
        client.social = Some(id);
        if moving {
            client.send(Intent::Steer(Point::default()));
        }
    }

    fn select(
        &mut self,
        pointer: &Pointer,
        client: &mut WorldClient,
        visible: &mut Visibility,
        cursor: Vec2,
        pick: Option<Pick>,
        focused: bool,
    ) -> bool {
        let person = pick.and_then(Pick::walk).and_then(|(_, person)| person);
        if let Some(id) = pointer.watch(cursor, person) {
            self.suspend(true);
            *visible = Visibility::Hidden;
            client.send(Intent::Watch(id));
        } else if let Some(Person::Guest(id)) = person
            && let Some(world) = client.view.as_deref()
        {
            let at = world.me.at;
            self.select_guest(client, visible, id, at);
        } else if focused && let Some(world) = client.view.as_deref() {
            if matches!(pick, Some(Pick::Waypoint)) {
                client.open_atlas = true;
                client.send(Intent::Steer(Point::default()));
            } else if let Some(Pick::Trail(to)) = pick {
                // Clicking a trail sign takes the same walk as the atlas.
                client.atlas_trip = Some(AtlasTrip::Exit(world.me.zone, to));
            } else {
                return false;
            }
            self.suspend(true);
            *visible = Visibility::Hidden;
            client.following = None;
        } else {
            return false;
        }
        true
    }

    fn keyboard(
        &mut self,
        drive: &mut Drive,
        pointer: &Pointer,
        captured: bool,
        at: Point,
        now: f64,
    ) -> Option<Point> {
        let camera = pointer.camera.single().ok().map(|(_, pose)| pose);
        let direction = drive.sample(pointer.keys.as_deref(), camera, captured, now)?;
        *self = Self::default();
        if direction != Point::default() {
            // Preview the turn only. Never display a destination marker or
            // translate the character before the server approves a step.
            self.last = Some(Point {
                x: at.x + direction.x,
                z: at.z + direction.z,
            });
            self.turn_until = now + HOLD_DELAY;
        }
        Some(direction)
    }

    fn step(
        &mut self,
        world: &Snapshot,
        now: f64,
        click: bool,
        pick: Option<(Point, Option<Person>)>,
    ) -> Vec<Intent> {
        let mut intents = Vec::new();
        let moving = self.last.is_some_and(|at| at != world.me.at);
        if let Some((at, who)) = pick {
            if click {
                *self = Self {
                    follow: who,
                    turn_until: now + HOLD_DELAY,
                    ..default()
                };
            }
            self.until = now + TIMEOUT;
            if self.follow.is_none() {
                self.pending = Some(at);
            }
        }
        if now >= self.until {
            *self = Self::default();
        } else if let Some(person) = self.follow {
            let Some(at) = person.at(world) else {
                *self = Self::default();
                return intents;
            };
            // Leave room for one more patrol update in flight when walking
            // up to someone. A click already in range is answered at once.
            if world.can_reach(at)
                && (click || world.me.at.distance_squared(at) <= i64::from(REACH - 4).pow(2))
            {
                // A direct approach aims at the actor. Stop within speaking
                // distance to avoid walking through them while the panel opens.
                if moving {
                    intents.push(Intent::Steer(Point::default()));
                }
                if let Person::Inhabitant(id) = person
                    && let Some(npc) = world.npcs.iter().find(|npc| npc.id == id)
                {
                    intents.push(if npc.role == NpcRole::Enemy {
                        Intent::Challenge(id)
                    } else {
                        Intent::Talk(id)
                    });
                }
                *self = Self::default();
            } else if self.last.is_none() || (now >= self.next && self.last != Some(at)) {
                self.last = Some(at);
                intents.push(Intent::Move(at));
            }
        } else if now >= self.next
            && let Some(at) = self.pending.take()
            && self.last != Some(at)
        {
            self.last = Some(at);
            intents.push(if at == world.me.at {
                Intent::Steer(Point::default())
            } else {
                Intent::Move(at)
            });
        }
        if !intents.is_empty() {
            self.next = now + FOLLOW_INTERVAL;
        }
        // A blocked goal can end at its projected edge. Retire the marker
        // there even though the exact picked point will never be occupied.
        if self.previous != Some(world.me.at) || !intents.is_empty() {
            self.previous = Some(world.me.at);
            self.marker_until = now + 0.8;
        }
        intents
    }
}

/// The public enemy under the cursor. Hovering never creates a command.
#[derive(Resource, Default, PartialEq, Eq)]
pub struct EnemyHover(pub Option<u16>);

pub(super) fn inspect(
    pointer: Pointer,
    client: Option<Res<WorldClient>>,
    mut hover: ResMut<EnemyHover>,
) {
    let target = client.as_deref().and_then(|client| {
        let world = client.view.as_deref()?;
        if client.blocked || !world.npcs.iter().any(|n| n.role == NpcRole::Enemy) {
            return None;
        }
        let (window, true) = pointer.primary()? else {
            return None;
        };
        let cursor = window.cursor_position()?;
        if pointer.drop_at(cursor, world).is_some() {
            return None;
        }
        let Pick::Walk(_, Some(Person::Inhabitant(id))) =
            pointer.pick(cursor, window.scale_factor(), world, true)?
        else {
            return None;
        };
        if pointer
            .watch(cursor, Some(Person::Inhabitant(id)))
            .is_some()
        {
            return None;
        }
        world
            .npcs
            .iter()
            .any(|n| n.id == id && n.role == NpcRole::Enemy)
            .then_some(id)
    });
    hover.set_if_neq(EnemyHover(target));
}

pub(super) fn navigate(
    mut pointer: Pointer,
    mut hover: Option<ResMut<baylee_world_client_core::GroundHover>>,
    mut stage: ResMut<Stage>,
    client: Option<ResMut<WorldClient>>,
    time: Res<Time>,
    mut markers: Query<(&mut Route, &mut Drive, &mut Visibility, &mut Transform)>,
) {
    let scroll = pointer.scroll();
    if let Some(hover) = hover.as_deref_mut() {
        hover.0 = None;
    }
    let (Some(mut client), Ok((mut route, mut drive, mut visible, pose))) =
        (client, markers.single_mut())
    else {
        return;
    };
    if !client
        .view
        .as_ref()
        .is_some_and(|view| stage.view == View::Explore(view.me.zone, view.exit))
    {
        client.atlas_trip = None;
        return;
    }
    let Some((window, focused)) = pointer.primary() else {
        client.atlas_trip = None;
        return;
    };
    let now = time.elapsed_secs_f64();
    if !accept_ground_input(
        &mut client,
        &pointer,
        &mut route,
        &mut drive,
        &mut visible,
        focused,
        now,
    ) {
        return;
    }
    if scroll != 0.0 {
        stage.requested_zoom =
            (stage.requested_zoom * (-0.095 * scroll).exp()).clamp(camera::NEAR, camera::FAR);
    }
    let Some(world) = client.view.as_deref() else {
        return;
    };
    let cursor = window.cursor_position();
    let drop = cursor
        .filter(|_| focused)
        .and_then(|pos| pointer.drop_at(pos, world));
    if let Some(mut hover) = hover {
        hover.0 = drop.map(|d| d.prize);
    }
    let click = pointer.mouse.just_pressed(MouseButton::Left);
    if !click && route.until <= 0.0 {
        return;
    }
    if click {
        route.portal = None;
    }
    if let Some(intents) = route.collect(world, now, click, drop) {
        visible.set_if_neq(Visibility::Hidden);
        for intent in intents {
            client.send(intent);
        }
        return;
    }
    let down = focused && pointer.mouse.pressed(MouseButton::Left);
    let release = focused && pointer.mouse.just_released(MouseButton::Left);
    let pick = cursor
        .filter(|&pos| click || ((down || release) && route.steering(pos, now)))
        .and_then(|pos| pointer.pick(pos, window.scale_factor(), world, click));
    if click
        && let Some(cursor) = cursor
        && route.select(&pointer, &mut client, &mut visible, cursor, pick, focused)
    {
        return;
    }
    let Some(world) = client.view.as_deref() else {
        return;
    };
    let pick = pick.and_then(Pick::walk);
    let intents = route.step(world, now, click, pick);
    if !down {
        route.pressed = None;
    } else if click && matches!(pick, Some((_, None))) {
        route.pressed = cursor.map(|pos| (pos, now));
    }
    mark::place(
        &route,
        world.me.at,
        &time,
        click,
        client.reduce_motion,
        visible,
        pose,
    );
    if click && pick.is_some() {
        client.following = None;
    }
    for intent in intents {
        client.send(intent);
    }
}

/// Give keyboard steering, map travel and modal UI first refusal each frame.
fn accept_ground_input(
    client: &mut WorldClient,
    pointer: &Pointer,
    route: &mut Route,
    drive: &mut Drive,
    visible: &mut Mut<'_, Visibility>,
    focused: bool,
    now: f64,
) -> bool {
    let trip = client.atlas_trip.take();
    let Some(world) = client.view.as_deref() else {
        return false;
    };
    let click = pointer.mouse.just_pressed(MouseButton::Left);
    let inactive = client.exit || world.paused || world.battling;
    let locked = inactive || client.dialogue.is_some() || world.committed();
    // HUD input runs first. Mute held directions normally, but never let
    // the corresponding key-up replace the route just requested with T.
    let hud_route = client.keyboard_blocked
        && matches!(
            client.outbox.back(),
            Some(Intent::Move(_) | Intent::TownPortal)
        );
    let captured = locked || client.keyboard_blocked || !focused || click;
    if let Some(direction) = route.keyboard(drive, pointer, captured, world.me.at, now) {
        visible.set_if_neq(Visibility::Hidden);
        if !inactive && !hud_route {
            client.send(Intent::Steer(direction));
        }
    }
    // The map closes over the HUD. A stationary cursor may now be above
    // a tracker or chat. Neither owns the arrival the player already chose.
    // Check an existing journey before the pointer hover guard, but still
    // respect modal capture, focus loss, fresh clicks and keyboard takeover.
    if !locked
        && (trip.is_some() || (!captured && route.portal.is_some()))
        && let Some(view) = client.view.as_deref()
    {
        visible.set_if_neq(Visibility::Hidden);
        let intents = route.through_portal(view, now, trip.is_some(), trip);
        client.following = None;
        for intent in intents.unwrap_or_default() {
            client.send(intent);
        }
        return false;
    }
    if locked || hud_route || client.blocked {
        route.suspend(locked || hud_route || click);
        visible.set_if_neq(Visibility::Hidden);
        return false;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::snapshot;
    use baylee_world_protocol::{Footprint, near};

    #[test]
    fn protocol_positions_and_clicks_match_even_at_map_edges() {
        for radius in [Point::COMPACT, Point::LIMIT] {
            for x in -radius..=radius {
                let p = Point { x, z: -x };
                assert_eq!(tile(ground(p), radius), p);
            }
            assert_eq!(
                tile(Vec3::new(54.0, 0.0, -49.0), radius),
                Point {
                    x: radius,
                    z: -radius
                }
            );
        }
    }

    #[test]
    fn only_the_waypoint_opens_the_atlas_and_signposts_keep_the_lane_clear() {
        let above = |at| Ray3d::new(at + Vec3::Y * 10.0, Dir3::NEG_Y);
        for zone in Zone::ALL {
            let view = snapshot(zone);
            let at = view.waypoint();
            assert_eq!(portal(above(ground(at)), &view), Some(at), "{zone:?}");
            for gate in &view.exits {
                let lane = above(ground(gate.at));
                assert_eq!(portal(lane, &view), None, "{zone:?}");
                assert_eq!(signpost(lane, &view), None, "{zone:?}");
                for sign in trails::posts(gate, at) {
                    let direction = ground(gate.edge) - ground(gate.at);
                    assert!(sign.right().dot(direction) > 0.);
                    let hit = above(sign.translation);
                    assert_eq!(portal(hit, &view), None, "{zone:?}");
                    assert_eq!(signpost(hit, &view), Some(gate.to), "{zone:?}");
                }
            }
        }
    }

    #[test]
    fn dragging_back_to_the_hero_stops_without_routing_to_an_old_position() {
        let view = snapshot(Zone::Town);
        let mut route = Route::default();
        route.step(&view, 0.0, true, Some((view.exit, None)));
        assert_eq!(
            route.step(&view, 0.1, false, Some((view.me.at, None))),
            vec![Intent::Steer(Point::default())]
        );
    }

    #[test]
    fn a_tap_stays_fixed_and_dragging_flushes_the_latest_target_on_release() {
        let view = snapshot(Zone::Town);
        let start = Point { x: 0, z: 85 };
        let latest = Point { x: 12, z: 85 };
        let mut route = Route::default();
        assert_eq!(
            route.step(&view, 0.0, true, Some((start, None))),
            vec![Intent::Move(start)]
        );
        assert_eq!(route.preview(0.01), Some(start));
        route.pressed = Some((Vec2::ZERO, 0.0));
        assert!(!route.steering(Vec2::ONE, 0.01));
        assert!(route.steering(Vec2::ONE, HOLD_DELAY));
        assert!(route.steering(Vec2::X * 8.0, 0.01));
        for x in 1..=12 {
            let at = Point { x, ..start };
            assert!(
                route
                    .step(&view, f64::from(x) * 0.005, false, Some((at, None)))
                    .is_empty()
            );
        }
        route.pressed = None;
        assert_eq!(
            route.step(&view, 0.07, false, None),
            vec![Intent::Move(latest)]
        );
        assert!(route.step(&view, 0.25, false, None).is_empty());
        assert_eq!(route.preview(0.25), None);
    }

    #[test]
    fn a_single_enemy_click_approaches_then_challenges_once_without_dialogue() {
        let mut world = snapshot(Zone::Forest);
        let mut route = Route::default();
        let target = world.npcs.iter().find(|npc| npc.id == 7).unwrap().at;
        let click = Some((target, Some(Person::Inhabitant(7))));
        assert_eq!(route.step(&world, 0., true, click), [Intent::Move(target)]);
        world.me.at = Point {
            x: target.x,
            z: target.z + 15,
        };
        assert_eq!(
            route.step(&world, 1., false, None),
            [Intent::Steer(Point::default()), Intent::Challenge(7)]
        );
        assert!(route.step(&world, 1.1, false, None).is_empty());
        assert_eq!(route.step(&world, 2., true, click), [Intent::Challenge(7)]);
    }

    #[test]
    fn clicking_a_nearby_speaker_stops_an_existing_walk() {
        let view = snapshot(Zone::Town);
        let mut route = Route::default();
        route.step(&view, 0.0, true, Some((view.exit, None)));
        let guide = view
            .npcs
            .iter()
            .find(|npc| near(npc.at, view.me.at))
            .unwrap();
        let click = Some((guide.at, Some(Person::Inhabitant(guide.id))));
        assert_eq!(
            route.step(&view, 0.1, true, click),
            vec![Intent::Steer(Point::default()), Intent::Talk(guide.id)]
        );
    }

    #[test]
    fn a_nearby_speaker_behind_a_wall_requires_a_detour_before_conversation() {
        let mut view = snapshot(Zone::Town);
        let at = Point { x: 10, z: 0 };
        view.me.at = Point { x: -10, z: 0 };
        let id = view.npcs[0].id;
        view.npcs[0].at = at;
        view.obstacles = vec![Footprint::Rect {
            min: Point { x: -1, z: -5 },
            max: Point { x: 1, z: 5 },
        }];
        assert!(near(view.me.at, at));
        let click = Some((at, Some(Person::Inhabitant(id))));
        let mut route = Route::default();
        assert_eq!(route.step(&view, 0.0, true, click), vec![Intent::Move(at)]);
        assert!(route.step(&view, 0.1, false, None).is_empty());
        view.me.at = Point { x: 9, z: 10 };
        assert_eq!(
            route.step(&view, 0.5, false, None),
            vec![Intent::Steer(Point::default()), Intent::Talk(id)]
        );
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
            vec![Intent::Steer(Point::default()), Intent::Talk(id)]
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
