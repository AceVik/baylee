//! How large the own pictures are, how many go out in a second and how many
//! bits they get.
//!
//! What people see first is a picture that stands still, then one that is
//! small, and last one that is a little soft. So bits give way first, then the
//! size, and the number of pictures only for a machine that cannot keep up
//! with the smallest size. Everything gives way at once and comes back late:
//!
//! - Bits follow the line down with the next picture, and up by a fifth a
//!   second, or faster to what it is known to carry.
//! - A guess of a line's room climbs until pictures wait in front of it, for
//!   half a second at times, and the voice waits behind them. So where the
//!   trip began to grow is remembered as the line's edge: bits go down until
//!   nothing waits, come back to just below it, stay there, and only then
//!   feel their way past it.
//! - A size is left when it has had less than it can live with for a second,
//!   and a larger one is tried after ten calm seconds in which the line had
//!   room for it and a fourth more. Between the two lies nearly half of what
//!   a size needs, so a line that wobbles changes nothing.
//! - A larger size that did not last is not tried again for a minute, then
//!   for two, and so on.
//! - A line that says nothing for most of a second, as Wi-Fi does now and
//!   then, is no narrow one: one long trip only puts off what is larger.
//!
//! What a size needs was measured with the hardware of three makers: the bits
//! from which on a picture looks better than the next smaller one at the same
//! bits, both shown equally large, between a talking head and a busy street
//! and nearer to the head. Nothing here reads a clock.

use std::time::{Duration, Instant};

use crate::wire::{Coding, Note};

/// The longer side of the sizes, and the kbit/s from which on each is worth
/// it: for AV1, 16 to 9 and 30 pictures a second.
const SIZES: [(u32, f64); 8] = [
    (320, 55.),
    (480, 110.),
    (640, 170.),
    (960, 280.),
    (1280, 620.),
    (1920, 1500.),
    (2560, 2600.),
    (3840, 5200.),
];
/// Pictures a second, the last thing to go down.
const RATES: [u32; 4] = [30, 24, 20, 15];

/// A size is tried when there is so much more than it needs.
const ENTER: f64 = 1.25;
/// And left when there is only so much of that.
const LEAVE: f64 = 0.7;
/// With so many times of what it needs nobody sees more bits.
const ENOUGH: f64 = 3.5;
/// What of the room is used: the rest is for what an encoder spends too much.
const SHARE: f64 = 0.92;
/// Below this there are no pictures, and again from this on.
const LEAST: f64 = 80_000.;
const AGAIN: f64 = 120_000.;

/// So long a size may have too little, and so long if it has next to nothing.
const SHORT: Duration = Duration::from_millis(1000);
const SHORTEST: Duration = Duration::from_millis(300);
/// So long it has to go well before a larger size: at first, later, after
/// one that did not last, and at most.
const HASTE: Duration = Duration::from_millis(1500);
const CALM: Duration = Duration::from_secs(10);
const PENANCE: Duration = Duration::from_secs(60);
const LONGEST: Duration = Duration::from_secs(600);
/// A long trip has to last so long to mean something: until it was measured a
/// second time.
const LASTS: Duration = Duration::from_millis(1200);
/// What takes so much longer than usual waited in front of the line.
const WAITS: Duration = Duration::from_millis(35);
/// So long a machine may be too slow, and the other side's window smaller.
const SLOW: Duration = Duration::from_secs(2);

/// What is known right now.
#[derive(Clone, Copy, Debug)]
pub struct Signs {
    /// Bits a second that the voice leaves for pictures.
    pub spare: u64,
    /// The share of our packets that the other side misses.
    pub loss: f32,
    /// There and back.
    pub trip: Duration,
    /// How long the last picture kept the own machine busy, or nothing at all.
    pub busy: Duration,
    /// The camera's pictures: pixels in a line and lines.
    pub camera: (u32, u32),
    /// And how many it gives a second.
    pub pace: u32,
    /// The longer side at most, for a machine that is hot or runs low.
    pub most: u32,
    /// What the other side says of itself.
    pub theirs: Note,
}

/// What the pictures should be.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Goal {
    /// Their longer side at most.
    pub side: u32,
    /// How many a second.
    pub rate: u32,
    /// Bits in a second.
    pub bits: u32,
}

/// Why there should be none.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rest {
    /// The line has room for the voice only, which whoever talks should know.
    Narrow,
    /// The other side shows none.
    Unseen,
}

/// A time that something has to last before it counts.
#[derive(Clone, Copy, Debug, Default)]
struct Since(Option<Instant>);

impl Since {
    /// Whether it has been so for this long.
    fn lasts(&mut self, now: Instant, so: bool, long: Duration) -> bool {
        if !so {
            self.0 = None;
            return false;
        }
        now.saturating_duration_since(*self.0.get_or_insert(now)) >= long
    }
}

/// How long to wait for a larger size, by what became of the last ones.
#[derive(Clone, Copy, Debug)]
struct Patience {
    wait: Duration,
    /// The last time something became larger, and smaller.
    rose: Option<Instant>,
    fell: Option<Instant>,
}

impl Patience {
    const fn new(wait: Duration) -> Self {
        Self {
            wait,
            rose: None,
            fell: None,
        }
    }

    /// It went down. If it had gone up shortly before, that was a mistake.
    fn fell(&mut self, now: Instant) {
        let lately = (self.wait * 6).max(PENANCE);
        let recent = |it: Instant| now.saturating_duration_since(it) < lately;
        if self.rose.take().is_some_and(recent) {
            self.wait = if self.wait < CALM {
                CALM
            } else {
                self.wait * 2
            };
            if self.wait > CALM {
                self.wait = self.wait.clamp(PENANCE, LONGEST);
            }
        } else if !self.fell.is_some_and(recent) {
            // The next step of the same fall changes nothing.
            self.wait = CALM;
        }
        self.fell = Some(now);
    }
}

/// The largest size that makes sense: what the camera gives and the other side
/// shows. A window that is dragged, or one that is asked for large and small
/// in turn, is followed a few times and then ever more rarely.
#[derive(Clone, Copy, Debug)]
struct Window {
    top: usize,
    /// Since when less is wanted, and the most of that; and the least of what
    /// is wanted beyond it.
    less: Option<(Instant, usize)>,
    more: Option<(Instant, usize)>,
    /// So long something larger has to be wanted.
    wait: Duration,
    rose: Option<Instant>,
}

impl Window {
    const fn new() -> Self {
        Self {
            top: SIZES.len() - 1,
            less: None,
            more: None,
            wait: SHORT,
            rose: None,
        }
    }

    /// This is wanted now.
    fn see(&mut self, now: Instant, wanted: usize) {
        let lasts = |since: Instant, long| now.saturating_duration_since(since) >= long;
        if wanted < self.top {
            self.more = None;
            let (since, most) = self.less.get_or_insert((now, wanted));
            *most = wanted.max(*most);
            if !lasts(*since, SLOW) {
                return;
            }
            self.top = *most;
            self.less = None;
            // Soon after it had become larger, that was for nothing.
            let recent = (self.wait * 6).max(PENANCE);
            if let Some(rose) = self.rose.take() {
                self.wait = if lasts(rose, recent) {
                    SHORT
                } else {
                    (self.wait * 2).min(LONGEST)
                };
            }
        } else {
            self.less = None;
            if wanted == self.top {
                self.more = None;
                return;
            }
            let (since, least) = self.more.get_or_insert((now, wanted));
            *least = wanted.min(*least);
            if lasts(*since, self.wait) {
                self.top = *least;
                self.more = None;
                self.rose = Some(now);
            }
        }
    }
}

/// Where the line filled up the last time.
#[derive(Clone, Copy, Debug)]
struct Edge {
    /// What was sent then.
    bits: f64,
    at: Instant,
    /// How long to stay below it.
    wait: Duration,
}

impl Edge {
    /// As much as may be sent: below the edge at first, next to it for long,
    /// and then ever faster past it.
    fn allows(&self, now: Instant) -> f64 {
        let waits = self.wait.as_secs_f64();
        let along = now.saturating_duration_since(self.at).as_secs_f64() / waits - 1.;
        self.bits * (0.95 + 0.1 * along.powi(3))
    }
}

/// The shortest trip of the last half minute or so.
#[derive(Clone, Copy, Debug)]
struct Shortest {
    last: Duration,
    this: Duration,
    since: Instant,
}

impl Shortest {
    fn see(&mut self, now: Instant, trip: Duration) -> Duration {
        if now.saturating_duration_since(self.since) > Duration::from_secs(20) {
            (self.last, self.this, self.since) = (self.this, trip, now);
        }
        self.this = self.this.min(trip);
        self.last.min(self.this)
    }
}

/// Decides on the own pictures for as long as a call lasts.
#[derive(Clone, Debug)]
pub struct Ladder {
    /// How much more this coding needs than AV1.
    weight: f64,
    /// The size, and the number of pictures.
    at: usize,
    rate: usize,
    bits: f64,
    began: bool,
    rests: bool,
    looked: Instant,
    /// Since when there is room for each size.
    room: [Since; SIZES.len()],
    climb: Patience,
    short: Since,
    starved: Since,
    long: Since,
    trip: Option<Shortest>,
    fills: Since,
    /// Since when things wait, and whether for long.
    late: (Since, bool),
    /// What went through without waiting.
    proven: f64,
    /// When the line was last left to empty itself.
    emptied: Instant,
    /// What was sent when that began, and whether it has lasted.
    before: f64,
    full: bool,
    edge: Option<Edge>,
    /// Since when the line seems to have become wider.
    wider: Since,
    /// How much of a picture's time the machine works, and the other side's.
    load: f64,
    /// How much of that grows with the pixels, from 0 to 1, once it is known.
    /// Waiting for a card that has other things to do does not.
    grows: Option<f64>,
    /// When the size last changed, how long a picture took before, and how many
    /// times the pixels it has since.
    turned: (Instant, Option<(f64, f64)>),
    slow: Since,
    lags: Since,
    machine: Patience,
    /// The size a slow machine has to do with, until then.
    held: Option<(usize, Instant)>,
    window: Window,
    wake: Patience,
    wakes: Since,
    dark: Since,
    /// Bits on their way to the line, and when that was so.
    queue: f64,
    queued: Instant,
    drain: f64,
}

/// How many times the pixels of one size another one has.
fn larger(from: usize, to: usize) -> f64 {
    let side = |at: usize| f64::from(SIZES[at].0);
    (side(to) / side(from)).powi(2)
}

impl Ladder {
    /// For pictures that are coded like this.
    #[must_use]
    pub fn new(now: Instant, coding: Coding) -> Self {
        let mut ladder = Self {
            weight: 1.,
            at: 0,
            rate: 0,
            bits: LEAST,
            began: false,
            rests: false,
            looked: now,
            room: [Since::default(); SIZES.len()],
            climb: Patience::new(HASTE),
            short: Since::default(),
            starved: Since::default(),
            long: Since::default(),
            trip: None,
            fills: Since::default(),
            late: (Since::default(), false),
            proven: 0.,
            before: 0.,
            full: false,
            emptied: now,
            edge: None,
            wider: Since::default(),
            load: 0.,
            grows: None,
            turned: (now, None),
            slow: Since::default(),
            lags: Since::default(),
            machine: Patience::new(CALM),
            held: None,
            window: Window::new(),
            wake: Patience::new(Duration::from_secs(5)),
            wakes: Since::default(),
            dark: Since::default(),
            queue: 0.,
            queued: now,
            drain: LEAST,
        };
        ladder.coding(coding);
        ladder
    }

    /// Pictures are coded like this from now on.
    pub fn coding(&mut self, coding: Coding) {
        self.weight = match coding {
            Coding::Av1 => 1.,
            Coding::H265 => 1.1,
            Coding::H264 => 1.45,
        };
    }

    /// Bits a second from which on a size is worth it, at the number of
    /// pictures there is now.
    fn needs(&self, at: usize, signs: &Signs) -> f64 {
        // A camera may give fewer pictures in the dark. Each then weighs more,
        // since more has changed.
        let pace = f64::from(self.pace(signs)) / f64::from(RATES[0]);
        // And its pictures may be less wide.
        let (wide, high) = signs.camera;
        let (long, other) = (wide.max(high).max(1), wide.min(high).max(1));
        let shape = f64::from(other) / f64::from(long) * 16. / 9.;
        SIZES[at].1 * 1000. * self.weight * pace.powf(0.6) * shape
    }

    fn pace(&self, signs: &Signs) -> u32 {
        RATES[self.rate].min(signs.pace.max(5))
    }

    /// Takes in what is known now, and says what the pictures should be. Best
    /// asked some times a second, and before every picture at most.
    ///
    /// # Errors
    /// Why there should be none.
    pub fn look(&mut self, now: Instant, signs: &Signs) -> Result<Goal, Rest> {
        let passed = now.saturating_duration_since(self.looked).as_secs_f64();
        self.looked = now;
        let spare = signs.spare as f64;
        self.drain = spare.max(1.);
        let waits = self.waits(now, signs.trip);
        let loss = f64::from(signs.loss.clamp(0., 1.));
        // Lost packets are sent once more. But those that are lost in front of
        // a full line say how much it carries.
        let lost = if waits > WAITS * 2 {
            (1.5 * loss).min(0.8)
        } else {
            (1.5 * loss).min(0.3)
        };
        let guess = (spare * (SHARE - lost)).max(self.proof(passed, waits, loss));
        // One trip may be long by chance, two are not, and neither is one with
        // losses.
        let lasts = self.late.0.lasts(now, waits > WAITS, LASTS);
        let overflows = waits > WAITS * 4 && loss > 0.08;
        self.late.1 = lasts || overflows;
        // What goes in now would only push out something else.
        if overflows && now >= self.emptied + LASTS {
            self.emptied = now;
            self.flow(now);
            self.queue = self.queue.max(waits.as_secs_f64() * self.drain);
        }
        self.find_edge(now, guess, waits);
        // What the size goes by, and what the next pictures may weigh: for a
        // moment that is less, so that nothing waits any more.
        let room = (self.edge).map_or(guess, |edge| guess.min(edge.bits.max(edge.allows(now))));
        let now_room = self.allows(now, guess, waits);

        if signs.theirs.side == 0 || signs.most == 0 || signs.camera.0 == 0 {
            self.room = [Since::default(); SIZES.len()];
            return Err(Rest::Unseen);
        }
        self.see_top(now, signs);
        if !self.began {
            self.began = true;
            // The first guess of a line is a careful one.
            self.at = self.fitting(room, signs).min(3).min(self.window.top);
            self.turned = (now, None);
            self.bits = room;
        }
        if self.rests(now, room) {
            return Err(Rest::Narrow);
        }

        let calm = self.calm(now, waits, signs);
        for at in 0..SIZES.len() {
            let fits = calm && room >= self.needs(at, signs) * ENTER;
            self.room[at].lasts(now, fits, Duration::ZERO);
        }
        self.watch_machine(now, signs);
        if !self.falls(now, room, signs) {
            self.climbs(now);
        }

        let most = self.needs(self.at, signs) * ENOUGH;
        let goal = now_room.min(most).max(LEAST * 0.6);
        // Up to where the line filled up it is known to carry them. And from
        // what arrives now the next guess is made: one that comes back slowly
        // finds itself on a line that seems to have no room.
        let known = self.edge.is_some_and(|edge| self.bits < 0.8 * edge.bits);
        let more = if known { 1. } else { 0.2 };
        self.bits = goal.min(self.bits.max(LEAST * 0.6) * (1. + more * passed.min(1.)));
        let (wide, high) = signs.camera;
        Ok(Goal {
            side: SIZES[self.at].0.min(wide.max(high)),
            rate: self.pace(signs),
            bits: self.bits as u32,
        })
    }

    /// The largest size that so many bits are enough for.
    fn fitting(&self, room: f64, signs: &Signs) -> usize {
        let fits = |at: &usize| room >= self.needs(*at, signs);
        (0..SIZES.len()).rev().find(fits).unwrap_or_default()
    }

    /// Nobody needs more than the camera gives and the other side shows.
    fn see_top(&mut self, now: Instant, signs: &Signs) {
        let camera = signs.camera.0.max(signs.camera.1);
        let side = (u32::from(signs.theirs.side) * 16).min(signs.most);
        // One that is a little too large is made smaller where it is shown.
        let holds = |most: u32| {
            let found = SIZES.iter().position(|(size, _)| *size >= most);
            found.unwrap_or(SIZES.len() - 1)
        };
        let top = holds(side.min(camera));
        if self.began {
            self.window.see(now, top);
        } else {
            self.window.top = top;
        }
        self.turns(now, self.at.min(self.window.top));
    }

    /// Whether the line has no room for pictures at all.
    fn rests(&mut self, now: Instant, room: f64) -> bool {
        if self.rests {
            if self.wakes.lasts(now, room >= AGAIN, self.wake.wait) {
                self.rests = false;
                self.wake.rose = Some(now);
                self.at = 0;
                self.bits = room;
                self.dark = Since::default();
            }
        } else if self.dark.lasts(now, room < LEAST, SHORT * 2) {
            self.rests = true;
            self.wake.fell(now);
            self.climb.fell(now);
            self.wakes = Since::default();
            self.room = [Since::default(); SIZES.len()];
        }
        self.rests
    }

    /// How much longer than usual something is on its way.
    fn waits(&mut self, now: Instant, trip: Duration) -> Duration {
        let shortest = self.trip.get_or_insert(Shortest {
            last: trip,
            this: trip,
            since: now,
        });
        trip.saturating_sub(shortest.see(now, trip))
    }

    /// A guess that comes down brings down what is sent, and with that what
    /// arrives, from which the next guess is made: a few steps later a good
    /// line seems to have no room at all. So what went through a moment ago
    /// without waiting counts as well.
    fn proof(&mut self, passed: f64, waits: Duration, loss: f64) -> f64 {
        if waits > WAITS * 2 || loss > 0.08 {
            self.proven = 0.;
        } else if waits <= WAITS {
            let share = passed.min(1.);
            self.proven += (self.bits - self.proven) * share;
        }
        self.proven * 0.75
    }

    /// Remembers what was sent when the line began to fill up.
    fn find_edge(&mut self, now: Instant, guess: f64, waits: Duration) {
        let fills = waits > WAITS;
        if fills && self.fills.0.is_none() {
            self.before = self.bits;
        }
        // Once each time: while it empties, what is sent says nothing.
        let found = self.fills.lasts(now, fills, LASTS);
        if found && !std::mem::replace(&mut self.full, found) {
            // One that is found again where it was is real: the next look past
            // it can wait.
            let wait = self.edge.map_or(CALM, |edge| {
                let again = (0.7..1.2).contains(&(self.before / edge.bits));
                if again {
                    (edge.wait * 2).min(CALM * 2)
                } else {
                    CALM
                }
            });
            self.edge = Some(Edge {
                bits: self.before,
                at: now,
                wait,
            });
        }
        self.full &= found;
        // While it is full, the guess comes down to what goes through.
        if let Some(edge) = self.edge.as_mut().filter(|_| found) {
            edge.bits = edge.bits.min(guess / 0.85);
            edge.at = now;
        }
        // Far past it, or resting, there is none. And a guess climbs to half
        // as much again on a line that is not used to its end, but not higher
        // unless the line became wider.
        let wider = self.edge.is_some_and(|edge| guess > 1.6 * edge.bits);
        let wider = self.wider.lasts(now, wider, CALM / 2);
        let past = |edge: Edge| edge.allows(now) >= 1.5 * guess;
        if self.rests || wider || self.edge.is_some_and(past) {
            self.edge = None;
        }
    }

    /// What may be sent so that nothing waits in front of the line.
    fn allows(&self, now: Instant, guess: f64, waits: Duration) -> f64 {
        // A trip that is long for another reason does not get shorter by it.
        // So it never takes more than a good part of what the guess says.
        let edge = self.edge.map_or(guess, |edge| edge.allows(now));
        let least = if self.late.1 { 0.25 } else { 0.7 };
        let drains = if waits > WAITS {
            (1. - 2. * waits.as_secs_f64()).clamp(least, 1.)
        } else {
            1.
        };
        guess.min(edge.max(0.65 * guess)) * drains
    }

    /// Whether the line is at ease and hardly anything is lost.
    fn calm(&mut self, now: Instant, waits: Duration, signs: &Signs) -> bool {
        let long = waits > Duration::from_millis(80).max(signs.trip / 3);
        let late = signs.theirs.late > 62;
        !self.long.lasts(now, long || late, LASTS) && signs.loss <= 0.08
    }

    /// Goes to another size, and keeps what there is to compare it with.
    fn turns(&mut self, now: Instant, at: usize) {
        if at == self.at {
            return;
        }
        let times = larger(self.at, at);
        let (since, last) = self.turned;
        let before = if now.saturating_duration_since(since) >= SLOW {
            Some((self.load / f64::from(RATES[self.rate]), times))
        } else {
            last.map(|(took, so_far)| (took, so_far * times))
        };
        self.turned = (now, before);
        self.load = self.expects(times);
        self.at = at;
    }

    /// The load with so many times the pixels.
    fn expects(&self, times: f64) -> f64 {
        self.load * (1. + self.grows.unwrap_or(1.) * (times - 1.))
    }

    /// Whether this machine can do with so many times the pixels.
    fn carries(&self, times: f64) -> bool {
        let load = self.expects(times);
        load < 0.5 || (load < 0.65 && load < self.load * 1.1)
    }

    /// Whether this machine and the other side keep up.
    fn watch_machine(&mut self, now: Instant, signs: &Signs) {
        let each = 1. / f64::from(self.pace(signs));
        let load = signs.busy.as_secs_f64() / each;
        // A single slow picture is none of its business.
        self.load += (load - self.load) * 0.1;
        if now.saturating_duration_since(self.turned.0) >= SLOW
            && let Some((took, times)) = self.turned.1.take()
            && (times - 1.).abs() > 0.1
            && took > 0.001
        {
            let took = self.load / f64::from(RATES[self.rate]) / took;
            self.grows = Some(((took - 1.) / (times - 1.)).clamp(0., 1.));
        }
        let theirs = signs.theirs.pace;
        let lags = theirs > 0 && f64::from(theirs) < 0.8 / each;
        let slow = self.slow.lasts(now, self.load > 2. / 3., SLOW);
        let lags = self.lags.lasts(now, lags, SLOW * 2);
        if !(slow || lags) {
            return;
        }
        self.machine.fell(now);
        let wait = self.machine.wait.max(PENANCE);
        let fewer = self.rate + 1 < RATES.len();
        let helps = self.grows.is_none_or(|grows| grows > 0.35);
        // Smaller pictures first, unless they take as long as large ones.
        let most = if self.at > 0 && (lags || helps || !fewer) {
            self.turns(now, self.at - 1);
            self.at
        } else {
            if fewer {
                self.load *= f64::from(RATES[self.rate + 1]) / f64::from(RATES[self.rate]);
                self.rate += 1;
            }
            if helps { self.at } else { SIZES.len() - 1 }
        };
        self.held = Some((most, now + wait));
        (self.slow, self.lags) = (Since::default(), Since::default());
    }

    /// Goes down if there are too few bits for this size.
    fn falls(&mut self, now: Instant, room: f64, signs: &Signs) -> bool {
        let needs = self.needs(self.at, signs);
        let starved = self.starved.lasts(now, room < needs * LEAVE / 2., SHORTEST);
        let short = self.short.lasts(now, room < needs * LEAVE, SHORT);
        if self.at == 0 || !(starved || short) {
            return false;
        }
        self.turns(now, self.fitting(room, signs).min(self.at - 1));
        self.climb.fell(now);
        (self.short, self.starved) = (Since::default(), Since::default());
        for room in &mut self.room {
            *room = Since::default();
        }
        true
    }

    /// Goes up if it went well for long enough.
    fn climbs(&mut self, now: Instant) {
        let held = self.held.filter(|(_, until)| now < *until);
        self.held = held;
        let most = held.map_or(self.window.top, |(at, _)| at.min(self.window.top));
        // Pictures before pixels.
        if self.rate > 0 && held.is_none() {
            let more = f64::from(RATES[self.rate - 1]) / f64::from(RATES[self.rate]);
            if self.load * more < 0.5 {
                self.rate -= 1;
                self.machine.rose = Some(now);
                self.held = Some((self.at, now + CALM));
                return;
            }
        }
        let goes = |at: &usize| {
            let long = self.room[*at]
                .0
                .is_some_and(|since| now.saturating_duration_since(since) >= self.climb.wait);
            long && self.carries(larger(self.at, *at))
        };
        // What a larger size costs here is tried once.
        let next = self.at + 1;
        let tries = self.grows.is_none() && self.load < 0.65 && next <= most;
        let tries = tries
            && self.room[next]
                .0
                .is_some_and(|since| now.saturating_duration_since(since) >= CALM);
        let found = (next..=most).rev().find(goes);
        if let Some(at) = found.or(tries.then_some(next)) {
            self.turns(now, at);
            (self.climb.rose, self.machine.rose) = (Some(now), Some(now));
        }
    }

    /// The most bits that pictures could do with soon. The line looks for so
    /// much and not for more.
    #[must_use]
    pub fn wants(&self, signs: &Signs) -> u64 {
        if self.rests {
            return (AGAIN * 1.5) as u64;
        }
        let next = (self.at + 1).min(self.window.top);
        let most = self.needs(next, signs) * ENTER * 1.2 / SHARE;
        let most = if next == self.at {
            self.needs(next, signs) * ENOUGH
        } else {
            most
        };
        most as u64
    }

    /// A picture of so many bytes went to the line.
    pub fn sent(&mut self, now: Instant, bytes: usize) {
        self.flow(now);
        self.queue += bytes as f64 * 8.;
    }

    /// Whether the next picture should go out. Not while so much of the last
    /// ones is still waiting that it would only come later.
    pub fn turn(&mut self, now: Instant) -> bool {
        self.flow(now);
        self.queue < 2. * self.drain / f64::from(RATES[self.rate])
    }

    fn flow(&mut self, now: Instant) {
        let passed = now.saturating_duration_since(self.queued).as_secs_f64();
        self.queued = now;
        self.queue = (self.queue - passed * self.drain).max(0.);
    }
}

#[cfg(test)]
mod tests;
