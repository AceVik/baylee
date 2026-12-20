//! How many codes are carried to Central, and whose come first.
//!
//! Only Central can tell a code from 64 digits somebody made up, so anyone who
//! can reach this gateway can have it ask, and Central answers a gateway
//! sixteen such questions a second. What is asked travels on places of its own:
//! rooms, ranked games, the heartbeat and above all the list of revoked
//! sessions never wait behind a stranger (found by the review of 20.12.2026,
//! which closed all of them with 384 addresses and one code a second each).
//!
//! **Nobody is shut out.** An address is a whole household, a school or half a
//! city behind its carrier, so what one of them does bars none of the others.
//! It costs the address its precedence, and that counts only while a second is
//! full: most of each second is anyone's, the rest is kept for callers who
//! brought no bad codes and do not come again and again. And in a full second
//! the lot decides, not who came first: one machine with ten codes a second
//! takes every place the moment it is free, and a player behind the same
//! address would never find one.
#![forbid(unsafe_code)]

use crate::auth::RateLimiter;
use parking_lot::Mutex;
use std::time::{Duration, Instant};
use tokio::sync::{Semaphore, SemaphorePermit};

/// How many codes are carried to Central in a second, whoever brings them: the
/// usual number, and the one it never passes.
const FOR_ANYONE: (u32, usize) = (8, 10);
/// And how many more for callers in good standing. Together they stay under
/// Central's sixteen (`central-identity`'s `PLAY_REDEEMS`): no question is spent
/// on "busy".
const KEPT: (u32, usize) = (4, 5);
/// How long a code Central did not know is remembered.
const REMEMBERED: Duration = Duration::from_secs(600);
/// With how many of them an address loses its good standing. One can be a
/// player's own, whose page was too slow for it.
const BAD_PER_ADDRESS: usize = 2;
/// The same for the IPv6 network it is in: whoever holds a `/48` has 65 536
/// addresses of the kind counted above.
const BAD_PER_NETWORK: usize = 16;
/// How often in a minute an address may come and keep its good standing: a page
/// has a place by then, if it is to be had (`web/boot.js`).
const CALLS_PER_ADDRESS: usize = 8;
/// The same for its IPv6 network.
const CALLS_PER_NETWORK: usize = 64;
/// How many may be on their way at once: one is there and back in a few
/// hundredths of a second.
const PLACES: usize = 4;
/// How long a code waits for a place; one is good for a minute.
const IN_LINE: Duration = Duration::from_secs(1);

/// The counts and the places.
pub(crate) struct Door {
    anyone: Share,
    kept: Share,
    bad: PerCaller,
    calls: PerCaller,
    places: Semaphore,
}

/// A part of each second.
struct Share {
    usual: f64,
    most: RateLimiter,
    calls: Mutex<Calls>,
}

/// How many came in the last second, near enough: the second under way and what
/// is left of the one before.
struct Calls {
    since: Instant,
    now: u32,
    before: u32,
}

/// One thing callers are counted by, for each address and each network.
struct PerCaller {
    address: RateLimiter,
    network: RateLimiter,
}

/// Who brings a code, as the counts name them. Nobody, for this machine: behind
/// a proxy the gateway was not told of (`BAYLEE_TRUSTED_PROXIES`) that is
/// everyone, and they cannot be told apart.
#[derive(Default)]
pub(super) struct Caller {
    /// `crate::rate_limit_ip`.
    pub(super) address: Option<String>,
    /// `crate::rate_limit_network`.
    pub(super) network: Option<String>,
}

impl PerCaller {
    fn new(window: Duration, address: usize, network: usize) -> Self {
        Self {
            address: RateLimiter::new(window, address),
            network: RateLimiter::new(window, network),
        }
    }

    /// Counts one more. `false` when the network or the address had its number,
    /// and then no new name is remembered.
    fn add(&self, caller: &Caller, now: Instant) -> bool {
        let more = |counts: &RateLimiter, name: &Option<String>| {
            name.as_ref().is_none_or(|name| counts.allow_at(name, now))
        };
        more(&self.network, &caller.network) && more(&self.address, &caller.address)
    }

    fn spent(&self, caller: &Caller, now: Instant) -> bool {
        let had = |counts: &RateLimiter, name: &Option<String>| {
            name.as_ref().is_some_and(|name| counts.spent_at(name, now))
        };
        had(&self.network, &caller.network) || had(&self.address, &caller.address)
    }
}

impl Share {
    fn new((usual, most): (u32, usize)) -> Self {
        Self {
            usual: f64::from(usual),
            most: RateLimiter::new(Duration::from_secs(1), most),
            calls: Mutex::new(Calls {
                since: Instant::now(),
                now: 0,
                before: 0,
            }),
        }
    }

    /// Whether this call gets a place: every one while there are enough, and as
    /// many of a crowd as there are places, whichever they are.
    fn takes(&self, now: Instant, lot: f64) -> bool {
        lot * self.calls.lock().add(now) <= self.usual && self.most.allow_at("", now)
    }
}

impl Calls {
    /// Counts one more and says how many that makes in a second.
    fn add(&mut self, at: Instant) -> f64 {
        const SECOND: Duration = Duration::from_secs(1);
        let passed = at.saturating_duration_since(self.since);
        if passed >= SECOND {
            self.before = if passed < SECOND * 2 { self.now } else { 0 };
            self.now = 0;
            self.since = if self.before == 0 {
                at
            } else {
                self.since + SECOND
            };
        }
        self.now += 1;
        let left = 1.0 - at.saturating_duration_since(self.since).as_secs_f64();
        f64::from(self.now) + f64::from(self.before) * left.max(0.0)
    }
}

impl Default for Door {
    fn default() -> Self {
        let minute = Duration::from_secs(60);
        Self {
            anyone: Share::new(FOR_ANYONE),
            kept: Share::new(KEPT),
            bad: PerCaller::new(REMEMBERED, BAD_PER_ADDRESS, BAD_PER_NETWORK),
            calls: PerCaller::new(minute, CALLS_PER_ADDRESS, CALLS_PER_NETWORK),
            places: Semaphore::new(PLACES),
        }
    }
}

impl Door {
    /// Whether this caller's code may be asked after now. "No" means this
    /// second and is held against nobody.
    pub(super) fn opens(&self, caller: &Caller) -> bool {
        // Without randomness every second goes to who came first.
        let mut lot = [0; 2];
        let _ = getrandom::fill(&mut lot);
        let lot = f64::from(u16::from_le_bytes(lot)) / f64::from(u16::MAX);
        self.opens_at(caller, Instant::now(), lot)
    }

    /// `lot` is drawn from 0 to 1.
    fn opens_at(&self, caller: &Caller, now: Instant, lot: f64) -> bool {
        let welcome = !self.bad.spent(caller, now) && self.calls.add(caller, now);
        (welcome && self.kept.takes(now, lot)) || self.anyone.takes(now, lot)
    }

    /// Central knew no such code, or not with that verifier.
    pub(super) fn was_bad(&self, caller: &Caller) {
        self.was_bad_at(caller, Instant::now());
    }

    fn was_bad_at(&self, caller: &Caller, now: Instant) {
        self.bad.add(caller, now);
    }

    /// A place on the way to Central, for one question.
    pub(super) async fn place(&self) -> Option<SemaphorePermit<'_>> {
        tokio::time::timeout(IN_LINE, self.places.acquire())
            .await
            .ok()?
            .ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn caller(network: u16, line: u16) -> Caller {
        Caller {
            address: Some(format!("2001:db8:{network:x}:{line:x}::/64")),
            network: Some(format!("2001:db8:{network:x}::/48")),
        }
    }

    const TENTH: Duration = Duration::from_millis(100);

    /// Lots as even as drawn ones, and the same ones each time.
    fn lots() -> impl FnMut() -> f64 {
        let mut last = 0.0_f64;
        move || {
            last = (last + 0.618_033_988_75).fract();
            last
        }
    }

    /// A stranger with ten codes a second, and now and then a player behind the
    /// same address who comes as often as the page does.
    #[test]
    fn a_neighbours_bad_codes_shut_nobody_out() {
        let (door, start, mut lot) = (Door::default(), Instant::now(), lots());
        let who = || caller(1, 1);
        let mut player = None;
        let mut longest = 0;
        for tenth in 0..6000_u32 {
            let now = start + TENTH * tenth;
            if door.opens_at(&who(), now, lot()) {
                door.was_bad_at(&who(), now);
            }
            if tenth % 300 == 50 {
                player = Some(tenth);
            }
            if let Some(since) = player
                && (tenth - since) % 20 == 0
                && door.opens_at(&who(), now + TENTH / 2, lot())
            {
                longest = longest.max(tenth - since);
                player = None;
            }
        }
        assert!(player.is_none());
        assert!(
            longest <= 100,
            "a player waited {longest} tenths of a second"
        );
    }

    /// While a second is full, whoever brought no bad code goes first.
    #[test]
    fn in_a_full_second_good_standing_goes_first() {
        let (door, start, mut lot) = (Door::default(), Instant::now(), lots());
        for n in 0..400 {
            for _ in 0..BAD_PER_ADDRESS {
                door.was_bad_at(&caller(n, 1), start);
            }
        }
        // Ten seconds of four hundred calls each, and one player in each.
        let (mut crowd, mut players) = (0, 0);
        for call in 0..4000_u32 {
            let now = start + Duration::from_micros(2500) * call;
            let one = u16::try_from(call % 400).unwrap();
            crowd += u32::from(door.opens_at(&caller(one, 1), now, lot()));
            if call % 400 == 200 {
                let player = u16::try_from(1000 + call / 400).unwrap();
                players += u32::from(door.opens_at(&caller(player, 1), now, lot()));
            }
        }
        assert_eq!(players, 10);
        assert!((50..=110).contains(&crowd), "{crowd} of the crowd");
        assert!(door.bad.spent(&caller(1, 1), start + TENTH));
        let later = start + REMEMBERED;
        assert!(!door.bad.spent(&caller(1, 1), later), "it is forgotten");
    }

    /// Coming again and again costs the precedence too, before Central has said
    /// anything.
    #[test]
    fn who_keeps_coming_yields_to_who_comes_now_and_then() {
        let door = Door::default();
        let start = Instant::now();
        for n in 0..8 {
            assert!(door.calls.add(&caller(1, 1), start + TENTH * n), "{n}");
        }
        assert!(!door.calls.add(&caller(1, 1), start + TENTH * 8));
        assert!(door.calls.add(&caller(1, 2), start + TENTH * 8));
        // It is asked after all the same while the second has room.
        assert!(door.opens_at(&caller(1, 1), start + TENTH * 9, 1.0));
    }

    #[test]
    fn a_network_is_one_caller_however_many_addresses_it_has() {
        let door = Door::default();
        let now = Instant::now();
        for line in 0..u16::try_from(BAD_PER_NETWORK).unwrap() {
            assert!(!door.bad.spent(&caller(1, 999), now));
            door.was_bad_at(&caller(1, line), now);
        }
        assert!(door.bad.spent(&caller(1, 999), now));
        assert!(!door.bad.spent(&caller(2, 1), now));
    }

    /// Central says "busy" to the seventeenth of a second, and is never told so
    /// many, however the lots fall.
    #[test]
    fn all_together_stay_under_what_central_takes() {
        let start = Instant::now();
        let nobody = |_| Caller::default();
        for who in [|n| caller(n, 1), nobody] {
            let door = Door::default();
            let in_one = (0..400)
                .filter(|&n| door.opens_at(&who(n), start, 0.0))
                .count();
            assert_eq!(in_one, FOR_ANYONE.1 + KEPT.1);
        }
        assert!(FOR_ANYONE.1 + KEPT.1 < 16);
    }

    #[test]
    fn a_second_is_counted_with_what_is_left_of_the_one_before() {
        let start = Instant::now();
        let mut calls = Calls {
            since: start,
            now: 0,
            before: 0,
        };
        let said: Vec<f64> = (0..40).map(|n| calls.add(start + TENTH * n)).collect();
        assert!((said[9] - 10.0).abs() < 1e-6);
        for full in &said[10..] {
            assert!((10.0..=11.1).contains(full), "ten a second, not {full}");
        }
        assert!((calls.add(start + TENTH * 100) - 1.0).abs() < 1e-6);
    }

    #[tokio::test(start_paused = true)]
    async fn who_finds_no_place_is_told_so_and_holds_none() {
        let door = Door::default();
        let mut held = Vec::new();
        for _ in 0..PLACES {
            held.push(door.place().await.unwrap());
        }
        assert!(door.place().await.is_none());
        held.pop();
        assert!(door.place().await.is_some());
    }
}
