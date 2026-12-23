//! Connections that have proven nothing yet, and how many of them there may be.
//!
//! Whoever is on the network can open connections and say nothing. So strangers
//! share a few places, and an address somebody at the party speaks from has
//! places of its own that no stranger can take.

use baylee_party_wire::limits::{
    ARRIVALS, ARRIVALS_KNOWN, ARRIVALS_PER_ADDRESS, KNOWN_PER_ADDRESS, STRANGERS,
    STRANGERS_PER_ADDRESS,
};
use baylee_protocol::seatrate::Allowance;
use std::collections::BTreeMap;
use std::net::IpAddr;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

const SECOND: Duration = Duration::from_secs(1);

#[derive(Debug)]
struct Inner {
    /// Who is waiting to prove something, one entry a connection.
    waiting: Vec<IpAddr>,
    /// Where each person at the party was last.
    people: BTreeMap<u32, IpAddr>,
    /// How fast each address may come. Only what is not whole again is kept, and
    /// the strangers' total bounds how many that are.
    pace: BTreeMap<IpAddr, Allowance>,
    /// How fast all strangers together may.
    all: Allowance,
}

/// The places at the door.
#[derive(Clone, Debug)]
pub(crate) struct Strangers(Arc<Mutex<Inner>>);

/// Why a connection is closed unread.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TooMany {
    /// From this address.
    OfTheirs,
    /// From everybody who is not at the party: others are kept out by it.
    Crowded,
}

/// One connection's place among them, given back when dropped.
#[derive(Debug)]
pub(crate) struct Stranger {
    all: Strangers,
    from: IpAddr,
}

impl Inner {
    fn knows(&self, address: IpAddr) -> bool {
        // Whoever is at this computer never waits for the network's strangers.
        address.is_loopback() || self.people.values().any(|one| *one == address)
    }
}

impl Strangers {
    pub fn new(now: Instant) -> Self {
        Self(Arc::new(Mutex::new(Inner {
            waiting: Vec::new(),
            people: BTreeMap::new(),
            pace: BTreeMap::new(),
            all: Allowance::every(now, SECOND / ARRIVALS.0, ARRIVALS.1),
        })))
    }

    /// A place for a connection from `from`.
    pub fn enter(&self, from: IpAddr, now: Instant) -> Result<Stranger, TooMany> {
        let mut inner = self.inner();
        let known = inner.knows(from);
        inner.pace.retain(|_, pace| !pace.whole(now));
        let (places, (rate, burst)) = if known {
            (KNOWN_PER_ADDRESS, ARRIVALS_KNOWN)
        } else {
            (STRANGERS_PER_ADDRESS, ARRIVALS_PER_ADDRESS)
        };
        let own = inner.waiting.iter().filter(|other| **other == from).count();
        let new = Allowance::every(now, SECOND / rate, burst);
        let mut pace = inner.pace.get(&from).copied().unwrap_or(new);
        let fits = own < places && pace.admit(now);
        if fits && !known {
            let strangers = inner.waiting.iter().filter(|one| !inner.knows(**one));
            if strangers.count() >= STRANGERS || !inner.all.admit(now) {
                // Not remembered: ever new addresses would fill the memory.
                return Err(TooMany::Crowded);
            }
        }
        inner.pace.insert(from, pace);
        if !fits {
            return Err(TooMany::OfTheirs);
        }
        inner.waiting.push(from);
        drop(inner);
        Ok(Stranger {
            all: self.clone(),
            from,
        })
    }

    /// Somebody at the party speaks from here now.
    pub fn know(&self, person: u32, address: IpAddr) {
        let mut inner = self.inner();
        if inner.people.insert(person, address) != Some(address) {
            // They may come faster than a stranger, from now on.
            inner.pace.remove(&address);
        }
    }

    /// Somebody is not at the party any more.
    pub fn forget(&self, person: u32) {
        self.inner().people.remove(&person);
    }

    fn inner(&self) -> MutexGuard<'_, Inner> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Drop for Stranger {
    fn drop(&mut self) {
        let mut inner = self.all.inner();
        if let Some(at) = inner.waiting.iter().position(|one| *one == self.from) {
            inner.waiting.swap_remove(at);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn address(host: u8) -> IpAddr {
        IpAddr::from([10, 0, 0, host])
    }

    #[test]
    fn strangers_share_their_places_and_a_place_comes_back() {
        let now = Instant::now();
        let strangers = Strangers::new(now);
        let mut inside = Vec::new();
        for host in 0..10 {
            for _ in 0..10 {
                inside.extend(strangers.enter(address(host), now));
            }
        }
        assert_eq!(inside.len(), STRANGERS);
        let of_one = inside.iter().filter(|one| one.from == address(0)).count();
        assert_eq!(of_one, STRANGERS_PER_ADDRESS);
        assert_eq!(
            strangers.enter(address(99), now).unwrap_err(),
            TooMany::Crowded
        );
        drop(inside.pop());
        assert!(strangers.enter(address(99), now).is_ok());
    }

    #[test]
    fn whoever_is_at_the_party_comes_in_past_any_crowd() {
        let now = Instant::now();
        let strangers = Strangers::new(now);
        strangers.know(1, address(200));
        let _crowd: Vec<_> = (0..=100)
            .flat_map(|host| (0..10).map(move |_| host))
            .filter_map(|host| strangers.enter(address(host), now).ok())
            .collect();
        assert!(strangers.enter(address(101), now).is_err());
        let own: Vec<_> = (0..KNOWN_PER_ADDRESS + 5)
            .filter_map(|_| strangers.enter(address(200), now).ok())
            .collect();
        assert_eq!(own.len(), KNOWN_PER_ADDRESS);
        assert!(strangers.enter([127, 0, 0, 1].into(), now).is_ok());
        // They went to another room, and nobody is at the old address.
        strangers.know(1, address(201));
        assert!(strangers.enter(address(201), now).is_ok());
        assert!(!strangers.inner().knows(address(200)));
        strangers.forget(1);
        assert!(strangers.enter(address(201), now).is_err());
    }

    #[test]
    fn a_flood_of_short_connections_is_slowed_down_and_remembered_in_little() {
        let start = Instant::now();
        let strangers = Strangers::new(start);
        let count = |from: &dyn Fn(u32) -> IpAddr, seconds: u32| {
            let mut entered = 0;
            for step in 0..seconds * 100 {
                let now = start + step * Duration::from_millis(10);
                entered += u32::from(strangers.enter(from(step), now).is_ok());
            }
            entered
        };
        let one = count(&|_| address(1), 10);
        assert!(one <= 10 * ARRIVALS_PER_ADDRESS.0 + ARRIVALS_PER_ADDRESS.1);
        let strangers = Strangers::new(start);
        let mut entered = 0;
        for step in 0..6000_u32 {
            let from = IpAddr::from((0x0a00_0000 + step).to_be_bytes());
            let now = start + step * Duration::from_millis(10);
            entered += u32::from(strangers.enter(from, now).is_ok());
            assert!(strangers.inner().pace.len() < 200);
        }
        assert!(entered <= 60 * ARRIVALS.0 + ARRIVALS.1, "{entered}");
        // And yet somebody who comes later does.
        let later = start + Duration::from_secs(70);
        assert!(strangers.enter(address(1), later).is_ok());
    }
}
