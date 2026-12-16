//! A single assignment's state. Changing ownership discards queued walks.

use std::collections::{BTreeMap, VecDeque};

use baylee_world_protocol::{
    Disposition, NpcOrder, NpcPosition, Point, Position, ZONE_LIMIT, Zone, rpg::MAX_SPEED_PERCENT,
};
use uuid::Uuid;

use crate::geometry::Line;
use crate::navigation::{Navigation, cost};
use crate::{World, ZoneSpec};

mod stride;
use stride::Remainder;

/// One fixed simulation step. A slow host never catches up by teleporting.
pub const TICK_MILLIS: u64 = 100;
/// The base walking and pursuit speed in decimetres per tick.
pub const WALK_STEP: u16 = 5;
/// At most two decimetres per patrol step.
pub const PATROL_STEP: u16 = 2;
const REST_TICKS: u16 = 32;
const DEPARTURE_WINDOW: u16 = 23;
// Clients refresh once per tick. Losing focus, a connection or a key-up
// cannot produce an unbounded walk, even before the lease is revoked.
const STEERING_TICKS: u8 = 3;

/// Maximum displacement in a single tick at this walking speed.
#[must_use]
pub fn walk_step_bound(speed_percent: u8) -> u16 {
    WALK_STEP + stride_increase(speed_percent).div_ceil(100)
}

fn stride_increase(speed_percent: u8) -> u16 {
    WALK_STEP * u16::from(speed_percent.min(MAX_SPEED_PERCENT))
}

/// Changed public coordinates only. Nothing here can affect an inventory.
#[derive(Default, Debug, Eq, PartialEq)]
pub struct Motion {
    /// Moved travellers, in stable actor ID order.
    pub actors: Vec<Position>,
    /// Moved inhabitants, in content order.
    pub npcs: Vec<NpcPosition>,
}

/// A region with one current owner. It borrows the validated content so that
/// staff can never serve a mix of two package versions within an assignment.
pub struct Simulation<'a> {
    zone: &'a ZoneSpec,
    present: bool,
    nav: &'a Navigation,
    actors: BTreeMap<Uuid, Traveller>,
    patrols: Vec<Roamer>,
}

struct Roamer {
    id: u16,
    walker: Walker,
    stops: VecDeque<Point>,
    wait: u16,
    aggressive: bool,
    held: bool,
    target: Option<Uuid>,
    /// A pursuit suspends the original patrol at its current sample. The
    /// second walker returns there by a legal route when the target escapes.
    pursuit: Option<Walker>,
}

impl Roamer {
    fn advance(
        &mut self,
        zone: &ZoneSpec,
        nav: &Navigation,
        actors: &BTreeMap<Uuid, Traveller>,
    ) -> Option<Point> {
        if self.held {
            return None;
        }
        let target = self
            .target
            .and_then(|id| actors.get(&id))
            .map(|p| p.walker.at());
        let origin = self.walker.at();
        if target.is_some() {
            self.pursuit.get_or_insert_with(|| Walker::new(origin));
        }
        if let Some(chase) = self.pursuit.as_mut() {
            let destination = target.unwrap_or(origin);
            chase.request = Some(destination);
            let step = chase.advance(
                zone,
                nav,
                if target.is_some() {
                    WALK_STEP
                } else {
                    PATROL_STEP
                },
            );
            if target.is_none() && chase.at() == origin {
                self.pursuit = None;
            }
            return step;
        }
        if self.wait > 0 {
            self.wait -= 1;
            return None;
        }
        if self.walker.idle() {
            self.walker.request = Some(*self.stops.front()?);
            self.stops.rotate_left(1);
        }
        let step = self.walker.advance(zone, nav, PATROL_STEP);
        if self.walker.idle() {
            self.wait = REST_TICKS;
        }
        step
    }
}

struct Traveller {
    walker: Walker,
    speed_percent: u8,
    /// Hundredths of a decimetre carried between active walking ticks.
    stride_carry: u16,
}

impl Traveller {
    fn advance(&mut self, zone: &ZoneSpec, nav: &Navigation) -> Option<Point> {
        if self.walker.idle() {
            return None;
        }
        let extra = self.stride_carry + stride_increase(self.speed_percent);
        self.stride_carry = extra % 100;
        self.walker.advance(zone, nav, WALK_STEP + extra / 100)
    }

    fn set_speed(&mut self, speed_percent: u8) {
        if self.speed_percent != speed_percent {
            self.speed_percent = speed_percent;
            self.stride_carry = 0;
        }
    }
}

struct Walker {
    line: Line,
    sample: u16,
    path: VecDeque<Point>,
    request: Option<Point>,
    lateral: Remainder,
    steering: Option<Steering>,
}

#[derive(Clone, Copy)]
struct Steering {
    heading: Point,
    ticks: u8,
}

impl Walker {
    fn new(at: Point) -> Self {
        Self {
            line: Line::new(at, at),
            sample: 0,
            path: VecDeque::new(),
            request: None,
            lateral: Remainder::default(),
            steering: None,
        }
    }

    fn at(&self) -> Point {
        self.line.at(self.sample)
    }

    fn idle(&self) -> bool {
        self.sample == self.line.length
            && self.path.is_empty()
            && self.request.is_none()
            && self.steering.is_none()
    }

    fn advance(&mut self, zone: &ZoneSpec, nav: &Navigation, speed: u16) -> Option<Point> {
        let last = self.at();
        if let Some(mut steering) = self.steering {
            let (next, lateral) = self.lateral.steer(zone, last, steering.heading, speed);
            self.line = Line::new(next, next);
            steering.ticks -= 1;
            self.steering = (steering.ticks > 0).then_some(steering);
            self.lateral = if self.steering.is_some() {
                lateral
            } else {
                Remainder::default()
            };
            return (next != last).then_some(next);
        }
        if let Some(to) = self.request.take()
            && to != self.path.back().copied().unwrap_or(self.line.end)
            && let Some(path) = nav.route(zone, last, to)
        {
            self.path = path;
            self.line = Line::new(last, last);
            self.sample = 0;
            if to == last {
                self.lateral = Remainder::default();
            }
        }
        while self.sample == self.line.length {
            self.line = Line::new(last, self.path.pop_front()?);
            self.sample = 0;
        }
        let goal = self.line.end;
        if last.distance_squared(goal) <= i64::from(speed).pow(2) && zone.traversable(last, goal) {
            self.sample = self.line.length;
            self.lateral = Remainder::default();
            return Some(self.around_corner(zone, last, speed));
        }
        // Keep sub-decimetre heading error across changes of destination. The
        // new segment must still have a proven escape, even near a tangent.
        let (next, remainder) = self.lateral.step(last, goal, speed);
        if zone.traversable(last, next) && zone.visible(next, goal) {
            self.line = Line::new(next, goal);
            self.sample = 0;
            self.lateral = remainder;
            return Some(next);
        }

        // The visibility proof for the original line includes every one of
        // these samples. Keep its origin until a new line is certified.
        self.lateral = Remainder::default();
        let end = (self.sample + speed).min(self.line.length);
        for i in (self.sample + 1..=end).rev() {
            let next = self.line.at(i);
            if last.distance_squared(next) <= i64::from(speed).pow(2)
                && zone.traversable(last, next)
            {
                self.sample = i;
                return Some(next);
            }
        }
        // Visibility proved the next rounded microstep at route creation.
        // If that ever changes, abandon the path instead of crossing scenery.
        debug_assert!(false, "route contains an obstructed step");
        *self = Self::new(last);
        None
    }

    /// Spend the tail of this stride on the next leg. Check both the length
    /// around the bend and the actual swept chord reported to the realm.
    fn around_corner(&mut self, zone: &ZoneSpec, last: Point, speed: u16) -> Point {
        let corner = self.line.end;
        let Some(&next) = self.path.front() else {
            return corner;
        };
        let remaining = u32::from(speed) * 100 - cost(last, corner);
        let outgoing = Line::new(corner, next);
        for sample in (1..=outgoing.length.min((remaining / 100) as u16)).rev() {
            let at = outgoing.at(sample);
            if at != last
                && cost(corner, at) <= remaining
                && last.distance_squared(at) <= i64::from(speed).pow(2)
                && zone.traversable(last, at)
            {
                self.path.pop_front();
                self.line = outgoing;
                self.sample = sample;
                return at;
            }
        }
        corner
    }
}

impl<'a> Simulation<'a> {
    /// A fresh lease has no players. Only the realm may restore a checkpoint.
    pub fn new(world: &'a World, id: Zone) -> Self {
        let zone = world.zone(id);
        let patrols = zone
            .npcs
            .iter()
            .filter_map(|npc| {
                let aggressive = npc.disposition == Disposition::Aggressive;
                let mut stops = VecDeque::new();
                if let Some(route) = zone.patrols.iter().find(|route| route.id == npc.id) {
                    stops.extend(&route.route);
                    stops.push_back(npc.at);
                } else if !aggressive {
                    return None;
                }
                Some(Roamer {
                    id: npc.id,
                    walker: Walker::new(npc.at),
                    stops,
                    // Stagger initial departures reproducibly after a handoff.
                    wait: REST_TICKS + npc.id % DEPARTURE_WINDOW,
                    aggressive,
                    held: false,
                    target: None,
                    pursuit: None,
                })
            })
            .collect();
        Self {
            zone,
            present: world.regions().contains(&id),
            nav: world.navigation(id),
            actors: BTreeMap::new(),
            patrols,
        }
    }

    /// Restore a legal checkpoint at base walking speed.
    pub fn enter(&mut self, id: Uuid, at: Point) -> bool {
        self.enter_at_speed(id, at, 0)
    }

    /// Restore a legal checkpoint and its walking speed. Duplicate
    /// admissions are idempotent and cannot rewind a moving actor.
    pub fn enter_at_speed(&mut self, id: Uuid, at: Point, speed_percent: u8) -> bool {
        if !self.present
            || id.get_version_num() != 7
            || !self.zone.walkable(at)
            || speed_percent > MAX_SPEED_PERCENT
        {
            return false;
        }
        if self.actors.contains_key(&id) {
            return true;
        }
        if self.actors.len() >= ZONE_LIMIT {
            return false;
        }
        self.actors.insert(
            id,
            Traveller {
                walker: Walker::new(at),
                speed_percent,
                stride_carry: 0,
            },
        );
        true
    }

    /// Apply a new walking speed, keeping any path or heading in progress.
    pub fn set_walk_speed(&mut self, id: Uuid, speed_percent: u8) -> bool {
        if speed_percent > MAX_SPEED_PERCENT {
            return false;
        }
        let Some(actor) = self.actors.get_mut(&id) else {
            return false;
        };
        actor.set_speed(speed_percent);
        true
    }

    /// Forget the actor and every pending command issued in this assignment.
    pub fn leave(&mut self, id: Uuid) {
        self.actors.remove(&id);
        for npc in &mut self.patrols {
            if npc.target == Some(id) {
                npc.target = None;
            }
        }
    }

    /// Replace the assignment's conversation holds and pursuits. A worker
    /// cannot target another zone or send neutral residents after a player.
    pub fn orders(&mut self, orders: &[NpcOrder]) {
        if orders.len() > self.zone.npcs.len() {
            return;
        }
        for npc in &mut self.patrols {
            npc.held = orders.contains(&NpcOrder::Hold(npc.id));
            npc.target = orders.iter().find_map(|order| match *order {
                NpcOrder::Pursue { enemy, target }
                    if npc.aggressive && npc.id == enemy && self.actors.contains_key(&target) =>
                {
                    Some(target)
                }
                _ => None,
            });
        }
    }

    /// Coalesce movement intent without computing routes on the socket path.
    /// The newest walkable request wins. The next tick still performs at
    /// most one search and one bounded movement step per actor.
    pub fn move_to(&mut self, id: Uuid, to: Point) -> bool {
        let Some(actor) = self.actors.get_mut(&id) else {
            return false;
        };
        if !self.zone.walkable(to) {
            return false;
        }
        let actor = &mut actor.walker;
        if actor.steering.take().is_some() {
            actor.lateral = Remainder::default();
        }
        actor.request = Some(to);
        true
    }

    /// Replace the current route with a short-lived heading. Zero stops at
    /// the worker's current position, including any tick already in flight.
    pub fn steer(&mut self, id: Uuid, direction: Point) -> bool {
        let Some(actor) = self.actors.get_mut(&id) else {
            return false;
        };
        if !direction.valid_steering() {
            return false;
        }
        let actor = &mut actor.walker;
        if direction == Point::default() || actor.steering.is_none() {
            *actor = Walker::new(actor.at());
        }
        if direction != Point::default() {
            actor.steering = Some(Steering {
                heading: direction,
                ticks: STEERING_TICKS,
            });
        }
        true
    }

    /// Advance the zone by one fixed step and report actual displacements.
    pub fn tick(&mut self) -> Motion {
        let mut frame = Motion::default();
        for (&id, actor) in &mut self.actors {
            if let Some(at) = actor.advance(self.zone, self.nav) {
                frame.actors.push(Position { id, at });
            }
        }
        for npc in &mut self.patrols {
            if let Some(at) = npc.advance(self.zone, self.nav, &self.actors) {
                frame.npcs.push(NpcPosition { id: npc.id, at });
            }
        }
        frame
    }
}
