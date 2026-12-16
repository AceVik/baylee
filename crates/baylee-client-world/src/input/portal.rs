//! The atlas selects a route, never an authoritative landing point.
use super::{HOLD_DELAY, Intent, Route, Snapshot, TIMEOUT};
use baylee_world_client_core::AtlasTrip;
use baylee_world_protocol::Point;

fn resolve(world: &Snapshot, trip: AtlasTrip) -> Option<(Point, bool, Intent)> {
    match trip {
        AtlasTrip::Exit(from, to) if from == world.me.zone => {
            let gate = world.exits.iter().find(|gate| gate.to == to)?;
            Some((gate.at, world.can_reach(gate.at), Intent::Travel))
        }
        AtlasTrip::Return(place) if world.me.portal == Some(place) => Some((
            place.town,
            world.can_reach_portal(place.town),
            Intent::TownPortal,
        )),
        _ => None,
    }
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
                until: now + TIMEOUT * 2.,
                turn_until: now + HOLD_DELAY,
                ..Self::default()
            };
            return Some(vec![Intent::Move(at)]);
        }
        Some(vec![])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_world_protocol::{ReturnPortal, Zone};

    #[test]
    fn choosing_the_other_exit_approaches_it_before_travelling_once() {
        let mut world = crate::tests::snapshot(Zone::Forest);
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
