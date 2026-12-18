use super::*;
use crate::tests::{
    interact,
    layout::{bounds, layout},
};
use baylee_client_kit::Role;
use baylee_world_client_core::AtlasTrip;
use baylee_world_protocol::{Command, RegionMap, ReturnPortal, Snapshot};

fn town() -> Box<Snapshot> {
    let mut city = snapshot();
    city.actors[0].id = city.me.id;
    city.routes = city.routes.with_waypoints([
        (Zone::Town, Point { x: 86, z: 70 }),
        (Zone::Forest, Point { x: -50, z: 80 }),
        (Zone::Dungeon, Point { x: 40, z: 155 }),
    ]);
    city.exit = Point { x: 0, z: -210 };
    city.exits[0].at = city.exit;
    assert!(city.valid());
    city
}

fn woods() -> Box<Snapshot> {
    let mut forest = town();
    forest.me.zone = Zone::Forest;
    forest.exits = vec![gate(Zone::Town, 200), gate(Zone::Dungeon, -210)];
    forest.exit = forest.exits[0].at;
    assert!(forest.valid());
    forest
}

#[test]
fn newly_entered_regions_unlock_the_portal_but_never_replace_the_walking_button() {
    let mut game = app();
    let mut city = town();
    city.me.discover_waypoint(Zone::Bloom);
    show(&mut game, Event::View(city.clone()));
    press(&mut game, "map", 0);
    assert!(control(&mut game, "atlas-trip", 0).is_some());
    for zone in Zone::ALL {
        assert!(control(&mut game, "atlas-waypoint", zone as u8).is_none());
    }
    city.me.discover_waypoint(Zone::Forest);
    city.me.discover_waypoint(Zone::Dungeon);
    show(&mut game, Event::View(city));
    assert!(control(&mut game, "atlas-trip", 0).is_some());
    assert!(control(&mut game, "atlas-waypoint", Zone::Forest as u8).is_some());
    assert!(control(&mut game, "atlas-waypoint", Zone::Bloom as u8).is_none());
    press(&mut game, "atlas-waypoint", Zone::Dungeon as u8);
    let client = game.world().resource::<WorldClient>();
    assert_eq!(
        client.atlas_trip,
        Some(AtlasTrip::Waypoint(Zone::Town, Zone::Dungeon))
    );
    assert!(client.outbox.is_empty());
}

#[test]
fn the_public_portal_opens_the_map_and_an_exit_still_crosses_on_foot() {
    let mut city = town();
    city.me.at = Point { x: 12, z: -194 };
    assert_eq!(Prompt::nearby(&city), Some(Prompt::Travel(Zone::Forest)));
    city.me.at = city.waypoint();
    assert_eq!(Prompt::nearby(&city), Some(Prompt::Waypoint));
    let mut game = app();
    show(&mut game, Event::View(city));
    interact(&mut game);
    game.update();
    assert!(control(&mut game, "atlas-trip", 0).is_some());
    assert!(game.world().resource::<WorldClient>().outbox.is_empty());
    let world = game.world_mut();
    let mut pins = world.query::<&Anchor>();
    for mini in [true, false] {
        assert_eq!(
            pins.iter(world)
                .filter(|mark| mark.chart.mini == mini && mark.subject == Subject::Waypoint)
                .count(),
            1
        );
    }
}

#[test]
fn extended_signposts_start_a_walk_while_short_exits_still_use_travel() {
    let mut forest = woods();
    forest.routes = RegionMap::starter().with_waypoints([(Zone::Forest, forest.waypoint())]);
    forest.exits[0].edge.z = 475;
    forest.exits[1].edge.z = -475;
    forest.exits.push(Exit {
        to: Zone::Fen,
        at: Point { x: 210, z: 65 },
        edge: Point { x: 475, z: 65 },
    });
    let trip = AtlasTrip::Exit(Zone::Forest, Zone::Dungeon);
    for z in [-210, -458] {
        forest.me.at = Point { x: 0, z };
        assert!(forest.valid());
        assert_eq!(Prompt::nearby(&forest), Some(Prompt::Trail(trip)));
        let mut game = app();
        show(&mut game, Event::View(forest.clone()));
        interact(&mut game);
        let client = game.world().resource::<WorldClient>();
        assert_eq!(client.atlas_trip, Some(trip));
        assert!(client.outbox.is_empty());
    }
    let mut city = town();
    city.me.at = Point { x: 12, z: -194 };
    let mut game = app();
    show(&mut game, Event::View(city));
    interact(&mut game);
    let client = game.world().resource::<WorldClient>();
    assert_eq!(client.atlas_trip, None);
    assert_eq!(client.outbox.front(), Some(&Command::Travel));
}

#[test]
fn a_route_in_the_wilds_may_approach_the_portal_but_stale_choices_are_rejected() {
    let mut forest = woods();
    let trip = AtlasTrip::Waypoint(Zone::Forest, Zone::Town);
    assert!(!forest.can_reach_portal(forest.waypoint()));
    assert!(trip.matches_view(&forest));
    for to in [Zone::Forest, Zone::Dungeon, Zone::Bloom] {
        assert!(!AtlasTrip::Waypoint(Zone::Forest, to).matches_view(&forest));
    }
    assert!(!AtlasTrip::Waypoint(Zone::Town, Zone::Forest).matches_view(&forest));
    forest.paused = true;
    assert!(!trip.matches_view(&forest));
    forest.paused = false;
    let mut game = app();
    show(&mut game, Event::View(forest));
    press(&mut game, "map", 0);
    press(&mut game, "atlas-waypoint", Zone::Town as u8);
    let client = game.world().resource::<WorldClient>();
    assert_eq!(client.atlas_trip, Some(trip));
    assert!(client.outbox.is_empty());
}

#[test]
fn motion_refreshes_travel_guidance_only_when_access_changes() {
    let forest = woods();
    let id = forest.me.id;
    let portal = forest.waypoint();
    let mut game = app();
    show(&mut game, Event::View(forest));
    press(&mut game, "map", 0);
    let button = |game: &mut App| control(game, "atlas-waypoint", Zone::Town as u8).unwrap();
    let walk = |game: &mut App, x: i16| {
        show(
            game,
            Event::Motion {
                zone: Zone::Forest,
                actors: vec![Position {
                    id,
                    at: Point {
                        x: portal.x + x,
                        z: portal.z,
                    },
                }],
                npcs: vec![],
            },
        );
        button(game)
    };
    let far = button(&mut game);
    assert_eq!(walk(&mut game, 48), far);
    let ready = walk(&mut game, 0);
    assert_ne!(ready, far);
    assert_eq!(walk(&mut game, 1), ready);
    assert_ne!(walk(&mut game, 48), ready);
}

#[test]
fn the_private_portal_keeps_its_exact_destination_beside_public_travel() {
    let mut city = town();
    let place = ReturnPortal {
        origin: Zone::Forest,
        at: Point { x: 32, z: -36 },
        town: Point { x: 18, z: 98 },
    };
    city.me.portal = Some(place);
    city.me.discover_waypoint(Zone::Forest);
    let mut game = app();
    show(&mut game, Event::View(city));
    press(&mut game, "map", 0);
    assert!(control(&mut game, "atlas-trip", 1).is_some());
    assert!(control(&mut game, "atlas-waypoint", Zone::Forest as u8).is_some());
    press(&mut game, "atlas-trip", 0);
    assert_eq!(
        game.world().resource::<WorldClient>().atlas_trip,
        Some(AtlasTrip::Return(place))
    );
}

#[test]
fn eleven_destinations_and_four_roads_fit_on_the_smallest_desktop() {
    let mut game = layout(UVec2::new(1280, 720));
    let mut city = frontier::capital();
    for zone in Zone::ALL {
        city.me.discover_waypoint(zone);
    }
    show(&mut game, Event::View(city));
    press(&mut game, "map", 0);
    game.update();
    let mut used = Vec::<Rect>::new();
    let actions = Zone::ALL
        .into_iter()
        .filter(|&z| z != Zone::Capital)
        .map(|zone| ("atlas-waypoint", zone as u8))
        .chain((0..4).map(|i| ("atlas-trip", i)));
    for (stop, index) in actions {
        let entity = control(&mut game, stop, index).unwrap();
        let world = game.world();
        let rect = bounds(world, entity);
        assert!(
            rect.width() >= 110. && rect.height() >= 43.,
            "{stop} {index} {rect:?}"
        );
        assert!(used.iter().all(|other| other.intersect(rect).is_empty()));
        used.push(rect);
        let mut ancestor = entity;
        while world.get::<Role>(ancestor) != Some(&Role::Scroll) {
            ancestor = world.get::<ChildOf>(ancestor).unwrap().parent();
        }
        let clip = bounds(world, ancestor);
        assert!(
            clip.contains(rect.min) && clip.contains(rect.max),
            "{stop} {index} {rect:?} in {clip:?}"
        );
    }
}
