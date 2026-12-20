//! How many codes are carried to Central, and for whom.
//!
//! Only Central can tell a code from 64 digits somebody made up, so anyone who
//! can reach this gateway can have it ask, and Central answers a gateway
//! sixteen such questions a second. Three counts stand before that question: a
//! caller whose codes are no good is soon not asked after at all, nor is the
//! network it is in, and all callers together stay under what Central takes.
//! What is asked then travels on places of its own. Rooms, ranked games, the
//! heartbeat and above all the list of revoked sessions never wait behind a
//! stranger (found by the review of 20.12.2026, which closed all of them with
//! 384 addresses and one code a second each).
#![forbid(unsafe_code)]

use crate::auth::RateLimiter;
use std::time::{Duration, Instant};
use tokio::sync::{Semaphore, SemaphorePermit};

/// How long a code that was no good is remembered.
const REMEMBERED: Duration = Duration::from_secs(600);
/// How many such codes one address may bring in that time. A household, a
/// school or a carrier shares one, and their good codes are not counted.
const BAD_PER_ADDRESS: usize = 10;
/// And the IPv6 network it is in: whoever holds a `/48` has 65 536 addresses
/// of the kind counted above.
const BAD_PER_NETWORK: usize = 40;
/// How many codes are carried to Central in any second, under its sixteen
/// (`central-identity`'s `PLAY_REDEEMS`): no question is spent on "busy".
const A_SECOND: usize = 12;
/// How many may be on their way at once: one is there and back in a few
/// hundredths of a second.
const PLACES: usize = 4;
/// How long a code waits for a place; one is good for a minute.
const IN_LINE: Duration = Duration::from_secs(1);

/// The counts and the places.
pub(crate) struct Door {
    address: RateLimiter,
    network: RateLimiter,
    all: RateLimiter,
    places: Semaphore,
}

/// Who brings a code, as the counts name them.
pub(super) struct Caller {
    /// `crate::rate_limit_ip`; none for this machine. Behind a proxy the
    /// gateway was not told of (`BAYLEE_TRUSTED_PROXIES`) that is everybody, and
    /// ten bad codes of one would shut out all the others.
    pub(super) address: Option<String>,
    /// `crate::rate_limit_network`.
    pub(super) network: Option<String>,
}

impl Default for Door {
    fn default() -> Self {
        Self {
            address: RateLimiter::new(REMEMBERED, BAD_PER_ADDRESS),
            network: RateLimiter::new(REMEMBERED, BAD_PER_NETWORK),
            all: RateLimiter::new(Duration::from_secs(1), A_SECOND),
            places: Semaphore::new(PLACES),
        }
    }
}

impl Door {
    /// Whether this caller's code may be asked after. It counts as no good
    /// until [`Self::forgive`] says otherwise, the one that finds the second
    /// full included: whoever keeps coming then is soon not heard, and a
    /// player's page comes four times.
    pub(super) fn opens(&self, caller: &Caller) -> bool {
        self.opens_at(caller, Instant::now())
    }

    fn opens_at(&self, caller: &Caller, now: Instant) -> bool {
        // First, so that one address cannot use up its neighbours' count.
        if let Some(address) = &caller.address
            && self.address.spent_at(address, now)
        {
            return false;
        }
        let counted = |counts: &RateLimiter, name: &Option<String>| {
            name.as_ref().is_none_or(|name| counts.allow_at(name, now))
        };
        counted(&self.network, &caller.network)
            && counted(&self.address, &caller.address)
            && self.all.allow_at("", now)
    }

    /// The code was good, or Central could not say: nothing is held against
    /// the caller.
    pub(super) fn forgive(&self, caller: &Caller) {
        if let Some(address) = &caller.address {
            self.address.give_back(address);
        }
        if let Some(network) = &caller.network {
            self.network.give_back(network);
        }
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

    /// One call each `step` from `start`, and how many of them were let in.
    fn let_in(door: &Door, calls: usize, start: Instant, who: impl Fn(usize) -> Caller) -> usize {
        let step = Duration::from_millis(200);
        (0..calls)
            .filter(|&n| door.opens_at(&who(n), start + step * u32::try_from(n).unwrap()))
            .count()
    }

    #[test]
    fn an_address_whose_codes_are_no_good_is_not_asked_after_for_long() {
        let door = Door::default();
        let start = Instant::now();
        assert_eq!(let_in(&door, 60, start, |_| caller(1, 1)), BAD_PER_ADDRESS);
        // Nor does it use up what its neighbours have.
        assert!(door.opens_at(&caller(1, 2), start + Duration::from_secs(20)));
        let later = start + REMEMBERED + Duration::from_secs(20);
        assert!(door.opens_at(&caller(1, 1), later), "it is forgotten");
    }

    #[test]
    fn a_network_is_one_caller_however_many_addresses_it_has() {
        let door = Door::default();
        let start = Instant::now();
        let line = |n| caller(1, u16::try_from(n).unwrap());
        assert_eq!(let_in(&door, 300, start, line), BAD_PER_NETWORK);
        assert!(door.opens_at(&caller(2, 1), start + Duration::from_secs(61)));
    }

    #[test]
    fn good_codes_are_not_counted() {
        let door = Door::default();
        let start = Instant::now();
        for n in 0..u32::try_from(BAD_PER_NETWORK * 3).unwrap() {
            let who = caller(1, 1);
            assert!(door.opens_at(&who, start + Duration::from_millis(200) * n));
            door.forgive(&who);
        }
    }

    #[test]
    fn whom_no_proxy_names_is_counted_with_everyone_alone() {
        let door = Door::default();
        let nobody = |_| Caller {
            address: None,
            network: None,
        };
        assert_eq!(let_in(&door, 100, Instant::now(), nobody), 100);
    }

    /// Central says "busy" to the seventeenth of a second; this says it first.
    #[test]
    fn all_together_stay_under_what_central_takes() {
        let door = Door::default();
        let now = Instant::now();
        let in_one = (0..400)
            .filter(|&n| door.opens_at(&caller(n, 1), now))
            .count();
        assert_eq!(in_one, A_SECOND);
        assert!(door.opens_at(&caller(500, 1), now + Duration::from_secs(1)));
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
