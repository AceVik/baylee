//! Connections that have proven nothing yet.

use crate::guesses::neighbour;
use baylee_party_wire::limits::{STRANGERS, STRANGERS_PER_ADDRESS};
use std::net::IpAddr;
use std::sync::{Arc, Mutex, PoisonError};

/// Who is waiting to prove something, one entry a connection.
#[derive(Clone, Debug, Default)]
pub(crate) struct Strangers(Arc<Mutex<Vec<IpAddr>>>);

/// One connection's place among them, given back when dropped.
#[derive(Debug)]
pub(crate) struct Stranger {
    all: Strangers,
    from: IpAddr,
}

impl Strangers {
    /// A place for a connection from `from`; `None` closes it unread.
    pub fn enter(&self, from: IpAddr) -> Option<Stranger> {
        let from = neighbour(from);
        let mut all = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let own = all.iter().filter(|other| **other == from).count();
        // Whoever is at this computer never waits for the network's strangers.
        let others = all.iter().filter(|other| !other.is_loopback()).count();
        if own >= STRANGERS_PER_ADDRESS || (others >= STRANGERS && !from.is_loopback()) {
            return None;
        }
        all.push(from);
        drop(all);
        Some(Stranger {
            all: self.clone(),
            from,
        })
    }
}

impl Drop for Stranger {
    fn drop(&mut self) {
        let mut all = self.all.0.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(at) = all.iter().position(|other| *other == self.from) {
            all.swap_remove(at);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn four_from_one_address_and_sixteen_in_all_and_a_place_comes_back() {
        let strangers = Strangers::default();
        let mut inside = Vec::new();
        for host in 0..10_u8 {
            for _ in 0..10 {
                inside.extend(strangers.enter(IpAddr::from([10, 0, 0, host])));
            }
        }
        assert_eq!(inside.len(), STRANGERS);
        let first = IpAddr::from([10, 0, 0, 0]);
        assert_eq!(
            inside.iter().filter(|one| one.from == first).count(),
            STRANGERS_PER_ADDRESS
        );
        assert!(strangers.enter(IpAddr::from([10, 0, 0, 99])).is_none());
        assert!(strangers.enter(IpAddr::from([127, 0, 0, 1])).is_some());
        drop(inside.pop());
        assert!(strangers.enter(IpAddr::from([10, 0, 0, 99])).is_some());
    }
}
