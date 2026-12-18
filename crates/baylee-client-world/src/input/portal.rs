//! The atlas selects a route, never an authoritative landing point.
use super::{HOLD_DELAY, Intent, Route, Snapshot, TIMEOUT};
use baylee_world_client_core::AtlasTrip;
use baylee_world_protocol::{Exit, Point, REACH};

/// Do not send a walker back to a signpost they have already passed on a
/// long road. A retry from inside a refused crossing needs one step away
/// before re-entry because the realm checks the transition into the site.
fn past_signpost(here: Point, gate: &Exit) -> bool {
    let (at, edge) = (gate.at, gate.edge);
    let delta = |a: i16, b: i16| i64::from(a) - i64::from(b);
    let (dx, dz) = (delta(edge.x, at.x), delta(edge.z, at.z));
    let (x, z) = (delta(here.x, at.x), delta(here.z, at.z));
    x * dx + z * dz > 0
        && (x * dz - z * dx).saturating_pow(2)
            <= i64::from(REACH).pow(2) * at.distance_squared(edge)
}

fn resolve(world: &Snapshot, trip: AtlasTrip) -> Option<(Point, bool, Intent)> {
    let (at, intent) = trip.departure(world)?;
    let ready = match trip {
        AtlasTrip::Exit(_, to) if matches!(intent, Intent::Move(_)) => {
            let gate = world.exits.iter().find(|gate| gate.to == to)?;
            !gate.at_crossing(world.me.at)
                && (world.can_reach(at) || past_signpost(world.me.at, gate))
        }
        AtlasTrip::Exit(..) => world.can_reach(at),
        AtlasTrip::Return(_) => world.can_reach_portal(at),
        AtlasTrip::Waypoint(from, _) => from.is_town() || world.can_reach_portal(at),
    };
    Some((at, ready, intent))
}

impl Route {
    pub(super) fn through_portal(
        &mut self,
        world: &Snapshot,
        now: f64,
        click: bool,
        selection: Option<AtlasTrip>,
    ) -> Option<Vec<Intent>> {
        if click {
            self.portal = selection;
        }
        let trip = self.portal?;
        let Some((at, ready, intent)) = resolve(world, trip).filter(|_| click || now < self.until)
        else {
            *self = Self::default();
            return Some(vec![]);
        };
        if ready {
            *self = Self::default();
            return Some(vec![intent]);
        }
        if click {
            *self = Self {
                portal: Some(trip),
                last: Some(at),
                previous: Some(world.me.at),
                until: now + TIMEOUT * 2.,
                turn_until: now + HOLD_DELAY,
                ..Self::default()
            };
            return Some(vec![Intent::Move(at)]);
        }
        // A winding path across a full wilderness can exceed thirty
        // seconds. Only an authoritative movement renews the deadline.
        // The expiry check above prevents a late packet reviving a trip.
        if self.previous != Some(world.me.at) {
            self.previous = Some(world.me.at);
            self.until = now + TIMEOUT * 2.;
        }
        Some(vec![])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_world_protocol::{Footprint, RegionMap, ReturnPortal, Zone};

    #[test]
    fn every_atlas_road_reaches_one_correct_handoff_in_the_worker() {
        use baylee_world_engine::{Simulation, World};
        let content = World::builtin().unwrap();
        for from in Zone::ALL {
            let mut view = crate::tests::snapshot(from);
            let area = content.zone(from);
            for gate in &area.exits {
                let id = view.me.id;
                let mut sim = Simulation::new(&content, from);
                view.me.at = area.spawn;
                assert!(sim.enter(id, view.me.at));
                let mut route = Route::default();
                let mut destination = None;
                for tick in 0..800 {
                    let selection = (tick == 0).then_some(AtlasTrip::Exit(from, gate.to));
                    let commands = route
                        .through_portal(&view, f64::from(tick) * 0.1, tick == 0, selection)
                        .unwrap_or_default();
                    match commands.as_slice() {
                        [Intent::Move(at)] => assert!(sim.move_to(id, *at)),
                        [Intent::Travel] => {
                            assert_eq!(gate.trail_end(), gate.at);
                            destination = area.gate(view.me.at);
                            break;
                        }
                        [] => {}
                        other => panic!("unexpected commands on {from:?} {gate:?}: {other:?}"),
                    }
                    let frame = sim.tick();
                    let at = frame.actors.first().expect("walking to the exit").at;
                    destination = area.crossing(view.me.at, at);
                    view.me.at = at;
                    if destination.is_some() {
                        assert_eq!(gate.trail_end(), gate.edge);
                        break;
                    }
                }
                assert_eq!(destination, Some(gate.to), "from {from:?} via {gate:?}");
                assert!(route.through_portal(&view, 81., false, None).is_none());
            }
        }
    }

    #[test]
    fn cities_can_jump_from_any_street_but_only_to_known_live_destinations() {
        for from in [Zone::Town, Zone::Capital, Zone::Harbor] {
            let mut world = crate::tests::snapshot(from);
            world.me.at = world.exit;
            assert!(!world.me.near_portal(world.waypoint()));
            let mut route = Route::default();
            let trip = AtlasTrip::Waypoint(from, Zone::Gorge);
            assert!(resolve(&world, trip).is_none());
            world.me.discover_waypoint(Zone::Gorge);
            assert_eq!(
                route.through_portal(&world, 0., true, Some(trip)),
                Some(vec![Intent::Waypoint(Zone::Gorge)])
            );
            assert!(route.through_portal(&world, 0.1, false, None).is_none());
            assert!(resolve(&world, AtlasTrip::Waypoint(from, from)).is_none());
            assert!(resolve(&world, AtlasTrip::Waypoint(Zone::Fen, Zone::Gorge)).is_none());
            world.routes = RegionMap::new([(from, Zone::Forest), (Zone::Forest, from)]);
            assert!(resolve(&world, trip).is_none());
        }
    }

    #[test]
    fn outdoor_waypoint_approach_waits_for_a_clear_path_and_confirmed_arrival() {
        let mut world = crate::tests::snapshot(Zone::Ridge);
        let at = Point { x: 10, z: 0 };
        world.routes = world.routes.with_waypoints([(Zone::Ridge, at)]);
        world.me.at = Point { x: -10, z: 0 };
        world.obstacles = vec![Footprint::Rect {
            min: Point { x: -1, z: -5 },
            max: Point { x: 1, z: 5 },
        }];
        assert!(world.me.near_portal(at));
        let trip = AtlasTrip::Waypoint(Zone::Ridge, Zone::Town);
        let mut route = Route::default();
        assert_eq!(
            route.through_portal(&world, 0., true, Some(trip)),
            Some(vec![Intent::Move(at)])
        );
        assert_eq!(route.through_portal(&world, 0.1, false, None), Some(vec![]));
        world.me.at = at;
        assert_eq!(
            route.through_portal(&world, 1., false, None),
            Some(vec![Intent::Waypoint(Zone::Town)])
        );
        assert!(route.through_portal(&world, 1.1, false, None).is_none());
    }

    #[test]
    fn atlas_walk_finishes_once_under_the_tracker_but_never_over_a_modal() {
        use crate::{
            Stage, View,
            input::{Drive, navigate},
        };
        use baylee_world_client_core::WorldClient;
        use bevy::{input::mouse::MouseWheel, prelude::*, window::PrimaryWindow};
        let world = crate::tests::snapshot(Zone::Town);
        let gate = world
            .exits
            .iter()
            .find(|e| e.to == Zone::Meadow)
            .unwrap()
            .at;
        let mut app = App::new();
        app.insert_resource(Stage {
            view: View::Explore(Zone::Town, world.exit),
            ..default()
        })
        .init_resource::<Time>()
        .init_resource::<ButtonInput<MouseButton>>()
        .init_resource::<WorldClient>()
        .add_message::<MouseWheel>()
        .add_systems(Update, navigate);
        app.world_mut().spawn((
            PrimaryWindow,
            Window {
                focused: true,
                ..default()
            },
        ));
        app.world_mut().spawn((
            Route::default(),
            Drive::default(),
            Visibility::Hidden,
            Transform::default(),
        ));
        {
            let mut client = app.world_mut().resource_mut::<WorldClient>();
            client.view = Some(Box::new(world));
            client.atlas_trip = Some(AtlasTrip::Exit(Zone::Town, Zone::Meadow));
            client.blocked = true;
            client.keyboard_blocked = true;
        }
        app.update();
        {
            let mut client = app.world_mut().resource_mut::<WorldClient>();
            assert_eq!(client.outbox.pop_front(), Some(Intent::Move(gate)));
            client.view.as_mut().unwrap().me.at = gate;
        }
        app.update();
        assert!(app.world().resource::<WorldClient>().outbox.is_empty());
        app.world_mut()
            .resource_mut::<WorldClient>()
            .keyboard_blocked = false;
        app.update();
        app.update();
        let mut client = app.world_mut().resource_mut::<WorldClient>();
        assert_eq!(client.outbox.pop_front(), Some(Intent::Travel));
        assert!(client.outbox.is_empty());
    }

    #[test]
    fn choosing_the_other_exit_approaches_it_before_travelling_once() {
        let mut world = crate::tests::snapshot(Zone::Gorge);
        world.me.at = world.exits[0].at;
        let gate = &world.exits[1];
        let trip = AtlasTrip::Exit(world.me.zone, gate.to);
        let mut route = Route::default();
        assert_eq!(
            route.through_portal(&world, 0., true, Some(trip)),
            Some(vec![Intent::Move(gate.at)])
        );
        world.me.at = gate.at;
        assert_eq!(
            route.through_portal(&world, 5., false, None),
            Some(vec![Intent::Travel])
        );
        assert!(route.through_portal(&world, 5.1, false, None).is_none());
        world.me.zone = gate.to;
        assert!(resolve(&world, trip).is_none());
    }

    #[test]
    fn extended_roads_walk_past_the_post_to_the_border_and_never_repeat_the_crossing() {
        let mut world = crate::tests::snapshot(Zone::Forest);
        let gate = *world.exits.iter().find(|e| e.to == Zone::Dungeon).unwrap();
        let trip = AtlasTrip::Exit(Zone::Forest, gate.to);
        let mut route = Route::default();
        assert_eq!(
            route.through_portal(&world, 0., true, Some(trip)),
            Some(vec![Intent::Move(gate.at)])
        );
        world.me.at = gate.at;
        assert_eq!(
            route.through_portal(&world, 8., false, None),
            Some(vec![Intent::Move(gate.edge)])
        );
        world.me.at = gate.edge;
        assert!(route.through_portal(&world, 13., false, None).is_none());
        assert!(route.portal.is_none());
        // Even a single decimetre short of the crossing, a fresh click must
        // keep walking outwards rather than turn back to the old signpost.
        for z in [-360, -445, -458, -459] {
            world.me.at = Point { x: 0, z };
            assert_eq!(
                route.through_portal(&world, 14., true, Some(trip)),
                Some(vec![Intent::Move(gate.edge)])
            );
            assert!(route.portal.is_none());
        }
        // When reselecting from a refused crossing, first leave its radius.
        world.me.at = Point { x: 0, z: -460 };
        assert_eq!(
            route.through_portal(&world, 15., true, Some(trip)),
            Some(vec![Intent::Move(gate.at)])
        );
        world.me.at.z += 1;
        assert_eq!(
            route.through_portal(&world, 16., false, None),
            Some(vec![Intent::Move(gate.edge)])
        );
        assert!(route.portal.is_none());
    }

    #[test]
    fn a_compact_legacy_trail_still_uses_explicit_travel() {
        let mut world = crate::tests::snapshot(Zone::Forest);
        let gate = &mut world.exits[0];
        gate.edge = Point { x: 0, z: 235 };
        let trip = AtlasTrip::Exit(Zone::Forest, gate.to);
        let at = gate.at;
        world.me.at = at;
        assert_eq!(resolve(&world, trip), Some((at, true, Intent::Travel)));
    }

    #[test]
    fn a_long_detour_can_finish_but_a_stalled_walk_cannot_restart() {
        let mut world = crate::tests::snapshot(Zone::Bloom);
        let gate = world
            .exits
            .iter()
            .find(|e| e.to == Zone::Summit)
            .unwrap()
            .at;
        let trip = AtlasTrip::Exit(Zone::Bloom, Zone::Summit);
        for moving in [true, false] {
            let mut route = Route::default();
            world.me.at = Point { x: 0, z: -450 };
            assert_eq!(
                route.through_portal(&world, 0., true, Some(trip)),
                Some(vec![Intent::Move(gate)])
            );
            if moving {
                world.me.at.z = 100;
            }
            assert_eq!(route.through_portal(&world, 20., false, None), Some(vec![]));
            world.me.at = gate;
            let expected = if moving { vec![Intent::Travel] } else { vec![] };
            assert_eq!(
                route.through_portal(&world, 32., false, None),
                Some(expected)
            );
            assert!(route.portal.is_none());
        }
    }

    #[test]
    fn approach_then_return_once_and_never_through_an_expired_gate() {
        let mut world = crate::tests::snapshot(Zone::Town);
        let town = world.me.at;
        world.me.portal = Some(ReturnPortal {
            origin: Zone::Forest,
            at: Point::default(),
            town,
        });
        world.me.at.z += 45;
        let mut route = Route::default();
        assert_eq!(
            route.through_portal(&world, 0., true, world.me.portal.map(AtlasTrip::Return)),
            Some(vec![Intent::Move(town)])
        );
        route.suspend(false);
        assert_eq!(route.portal, world.me.portal.map(AtlasTrip::Return));
        assert_eq!(route.through_portal(&world, 0.5, false, None), Some(vec![]));
        world.me.at = town;
        assert_eq!(
            route.through_portal(&world, 1., false, None),
            Some(vec![Intent::TownPortal])
        );
        assert!(route.through_portal(&world, 1.1, false, None).is_none());
        world.me.at.z += 45;
        route.through_portal(&world, 2., true, world.me.portal.map(AtlasTrip::Return));
        world.me.portal = None;
        assert_eq!(route.through_portal(&world, 2.1, false, None), Some(vec![]));
        assert!(route.portal.is_none());
    }
}
