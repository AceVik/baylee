//! Send a target selection once. Only the realm drives the route.
use super::{Intent, Point, Pointer, Route, Snapshot, Stage, View, WorldClient};
use baylee_world_client_core::Phase;
use baylee_world_protocol::{Actor, FOLLOW_RANGE, Zone};
use bevy::prelude::*;
use uuid::Uuid;

#[derive(Default)]
pub(crate) struct Follower {
    owner: Option<(Uuid, Zone)>,
    target: Option<Uuid>,
}

fn target(world: &Snapshot, id: Option<Uuid>) -> Option<&Actor> {
    let id = id.filter(|&id| id != world.me.id)?;
    world.actors.iter().find(|actor| {
        actor.id == id
            && !actor.busy
            && world.me.at.distance_squared(actor.at) <= FOLLOW_RANGE.pow(2)
    })
}

/// Whether the current projection has an available player within follow range.
#[must_use]
pub fn can_follow(world: &Snapshot, id: Uuid) -> bool {
    target(world, Some(id)).is_some()
}

fn overrides_follow(command: &Intent) -> bool {
    match command {
        Intent::Steer(direction) => *direction != Point::default(),
        Intent::Move(_)
        | Intent::Travel
        | Intent::Waypoint(_)
        | Intent::TownPortal
        | Intent::Talk(_)
        | Intent::Challenge(_)
        | Intent::Watch(_)
        | Intent::Pickup(_) => true,
        _ => false,
    }
}

pub(crate) fn walk(
    pointer: Pointer,
    stage: Res<Stage>,
    client: Option<ResMut<WorldClient>>,
    mut follower: Local<Follower>,
    mut routes: Query<(&mut Route, &mut Visibility)>,
) {
    let Some(mut client) = client else {
        *follower = Follower::default();
        return;
    };
    let Some(world) = client.view.as_deref() else {
        if client.following.is_some() {
            client.following = None;
        }
        *follower = Follower::default();
        return;
    };
    let owner = Some((world.me.id, world.me.zone));
    if follower.owner != owner {
        *follower = Follower { owner, ..default() };
    }
    // HUD and scene input have both run. A manual command should replace
    // the old follow destination directly, without a late stop behind it.
    if (client.following.is_some() || follower.target.is_some())
        && client.outbox.iter().any(overrides_follow)
    {
        client.following = None;
        *follower = Follower { owner, ..default() };
        return;
    }
    let exploring =
        client.phase == Phase::Exploring && !client.exit && !world.paused && !world.battling;
    let target = if exploring {
        target(world, client.following)
    } else {
        None
    };
    let live_target = target.map(|actor| actor.id);
    let captured = stage.view != View::Explore(world.me.zone, world.exit)
        || client.keyboard_blocked
        || client.dialogue.is_some()
        || world.committed()
        || !pointer.primary().is_some_and(|(_, focused)| focused);
    let selected = live_target.filter(|_| !captured);
    let intent = if follower.target == selected {
        None
    } else {
        follower.target = selected;
        exploring.then(|| selected.map_or(Intent::Steer(Point::default()), Intent::Follow))
    };
    if client.following != live_target {
        client.following = live_target;
    }
    if let Some(intent) = intent {
        if let Ok((mut route, mut visible)) = routes.single_mut() {
            route.suspend(true);
            visible.set_if_neq(Visibility::Hidden);
        }
        client.send(intent);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{guest, snapshot};
    use bevy::{input::mouse::MouseWheel, window::PrimaryWindow};

    #[test]
    fn following_requires_a_nearby_available_guest_in_the_current_projection() {
        let mut world = snapshot(Zone::Town);
        let at = Point {
            x: world.me.at.x,
            z: world.me.at.z - 200,
        };
        let actor = guest(at);
        let id = actor.id;
        world.actors.push(actor);
        assert!(target(&world, Some(id)).is_some());
        world.actors[0].at.z -= 1;
        assert!(target(&world, Some(id)).is_none());
        world.actors[0].at = at;
        world.actors[0].busy = true;
        assert!(target(&world, Some(id)).is_none());
        world.actors.clear();
        assert!(target(&world, Some(id)).is_none());
    }

    #[test]
    fn manual_movement_replaces_follow_and_a_departure_stops_the_route_once() {
        let mut world = snapshot(Zone::Town);
        let actor = guest(Point { x: 0, z: 100 });
        let id = actor.id;
        world.actors.push(actor);
        let mut app = App::new();
        app.insert_resource(Stage {
            view: View::Explore(Zone::Town, world.exit),
            ..default()
        })
        .insert_resource(WorldClient {
            phase: Phase::Exploring,
            following: Some(id),
            view: Some(Box::new(world)),
            ..default()
        })
        .init_resource::<Time>()
        .init_resource::<ButtonInput<MouseButton>>()
        .add_message::<MouseWheel>()
        .add_systems(Update, walk);
        app.world_mut().spawn((
            Window {
                focused: true,
                ..default()
            },
            PrimaryWindow,
        ));
        app.update();
        let own_move = Intent::Move(Point { x: 0, z: 70 });
        {
            let mut client = app.world_mut().resource_mut::<WorldClient>();
            assert_eq!(client.outbox.pop_front(), Some(Intent::Follow(id)));
            // The scene clears the selection on a ground click.
            client.following = None;
            client.send(own_move.clone());
        }
        app.update();
        {
            let mut client = app.world_mut().resource_mut::<WorldClient>();
            assert_eq!(client.outbox.drain(..).collect::<Vec<_>>(), [own_move]);
            assert!(client.following.is_none());
            client.following = Some(id);
        }
        app.update();
        {
            let mut client = app.world_mut().resource_mut::<WorldClient>();
            assert_eq!(client.outbox.pop_front(), Some(Intent::Follow(id)));
            client.view.as_mut().unwrap().actors.clear();
        }
        app.update();
        app.update();
        let mut client = app.world_mut().resource_mut::<WorldClient>();
        assert!(client.following.is_none());
        assert_eq!(
            client.outbox.drain(..).collect::<Vec<_>>(),
            [Intent::Steer(Point::default())]
        );
    }
}
