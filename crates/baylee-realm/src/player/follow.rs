//! A follow order binds two live sessions. Only worker-confirmed positions
//! can retarget the ordinary walking route.
use super::{Lease, Notice, Realm, RealmOut, WorkerDown, near};
use baylee_world_protocol::{FOLLOW_RANGE, Point, Zone};
use std::time::Duration;
use tokio::time::Instant;
use uuid::Uuid;

pub(crate) struct Follow {
    target: Uuid,
    pub(crate) destination: Option<Point>,
    next: Instant,
}

#[derive(Debug, PartialEq)]
enum Step {
    Wait,
    Brake,
    Walk(Point),
}

impl Follow {
    fn step(&mut self, here: Point, there: Point, clear: bool, now: Instant) -> Step {
        if clear
            && near(here, there)
            && (self.destination.is_none() || here.distance_squared(there) <= 22_i64.pow(2))
        {
            return if self.destination.take().is_some() {
                Step::Brake
            } else {
                Step::Wait
            };
        }
        if now < self.next
            || self
                .destination
                .is_some_and(|p| p.distance_squared(there) < 36)
        {
            return Step::Wait;
        }
        self.destination = Some(there);
        self.next = now + Duration::from_millis(250);
        Step::Walk(there)
    }
}

impl Realm<'_> {
    fn follow_pair(&self, session: Uuid, target: Uuid) -> Result<(Zone, Point, Point), Notice> {
        let me = self.players.get(&session).ok_or(Notice::Unavailable)?;
        let peer = self.players.get(&target).ok_or(Notice::Unavailable)?;
        if session == target || me.busy || peer.busy || self.groups.proposed(session).is_some() {
            return Err(Notice::Unavailable);
        }
        if me.c.zone != peer.c.zone || me.c.at.distance_squared(peer.c.at) > FOLLOW_RANGE.pow(2) {
            return Err(Notice::TooFar);
        }
        Ok((me.c.zone, me.c.at, peer.c.at))
    }

    pub(super) fn follow(&mut self, session: Uuid, hero: Uuid, now: Instant) -> Result<(), Notice> {
        let target = self.session_for(hero).ok_or(Notice::Unavailable)?;
        self.follow_pair(session, target)?;
        if self
            .follows
            .get(&session)
            .is_some_and(|f| f.target == target)
        {
            return Ok(());
        }
        self.stop_walk(session);
        self.follows.insert(
            session,
            Follow {
                target,
                destination: None,
                next: now,
            },
        );
        self.track_one(session, target, now);
        Ok(())
    }

    pub(crate) fn end_follows(&mut self, session: Uuid) {
        self.follows.remove(&session);
        let followers: Vec<_> = self
            .follows
            .iter()
            .filter_map(|(&id, f)| (f.target == session).then_some(id))
            .collect();
        for id in followers {
            self.stop_walk(id);
        }
    }

    pub(crate) fn track_followers(&mut self, zone: Zone, now: Instant) {
        let pairs: Vec<_> = self
            .follows
            .iter()
            .filter_map(|(&id, f)| {
                (self.players.get(&id)?.c.zone == zone).then_some((id, f.target))
            })
            .collect();
        for (id, target) in pairs {
            self.track_one(id, target, now);
        }
    }

    fn track_one(&mut self, session: Uuid, target: Uuid, now: Instant) {
        let Ok((zone, here, there)) = self.follow_pair(session, target) else {
            self.stop_walk(session);
            return;
        };
        let Some(Lease { worker, epoch }) = self.assignments.get(zone) else {
            return;
        };
        let Some(order) = self.follows.get_mut(&session) else {
            return;
        };
        let area = self.world.zone(zone);
        match order.step(
            here,
            there,
            near(here, there) && area.traversable(here, there),
            now,
        ) {
            Step::Wait => {}
            Step::Brake => self.brake(session),
            Step::Walk(to) => self.out.push(RealmOut::Worker {
                worker,
                message: WorkerDown::Move {
                    zone,
                    epoch,
                    id: self.players[&session].c.id,
                    to,
                },
            }),
        }
    }
}

#[test]
fn tracking_uses_server_time_and_brakes_only_with_clear_reach() {
    let now = Instant::now();
    let mut order = Follow {
        target: Uuid::now_v7(),
        destination: None,
        next: now,
    };
    let here = Point::default();
    let far = Point { x: 100, z: 0 };
    let close = Point { x: 20, z: 0 };
    assert_eq!(order.step(here, far, true, now), Step::Walk(far));
    assert_eq!(order.step(here, close, false, now), Step::Wait);
    let later = now + Duration::from_millis(250);
    assert_eq!(order.step(here, close, false, later), Step::Walk(close));
    assert_eq!(order.step(here, close, true, later), Step::Brake);
    assert_eq!(order.step(here, close, true, later), Step::Wait);
}
