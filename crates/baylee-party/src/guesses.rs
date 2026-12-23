//! How often the code may be tried.
//!
//! A guest with the wrong code learns it from the host's answer and hangs up
//! without a word, so every answer counts as wrong until the right proof
//! follows. Somebody on the network can take many addresses, so a limit per
//! address slows a clumsy guest and nobody else; what stops guessing is the
//! party's own count, which locks it.

use baylee_party_wire::limits::{TRIES_PER_MINUTE, WRONG_IN_ALL, WRONG_PER_ADDRESS, WRONG_WAIT};
use std::collections::BTreeMap;
use std::net::{IpAddr, Ipv6Addr};
use std::time::{Duration, Instant};

const MINUTE: Duration = Duration::from_secs(60);

/// One machine as far as its address tells: an IPv6 host picks its last 64 bits
/// as it likes.
pub(crate) fn neighbour(address: IpAddr) -> IpAddr {
    match address.to_canonical() {
        IpAddr::V6(address) if !address.is_loopback() => {
            IpAddr::V6(Ipv6Addr::from_bits(address.to_bits() & (u128::MAX << 64)))
        }
        address => address,
    }
}

#[derive(Debug, Default)]
struct Wrong {
    count: u32,
    /// Until when the address waits.
    until: Option<Instant>,
}

/// The tries of one party.
#[derive(Debug, Default)]
pub(crate) struct Guesses {
    /// By address, only those with something wrong. At most one a try since
    /// the last unlock, so never more than [`WRONG_IN_ALL`].
    addresses: BTreeMap<IpAddr, Wrong>,
    /// The tries of the last minute.
    recent: Vec<Instant>,
    /// Wrong ones since the last unlock.
    wrong: u32,
}

impl Guesses {
    /// How long `from` has to wait before it may try, if at all.
    pub fn wait(&mut self, from: IpAddr, now: Instant) -> Option<Duration> {
        self.recent
            .retain(|at| now.saturating_duration_since(*at) < MINUTE);
        let own = self
            .addresses
            .get(&neighbour(from))
            .and_then(|wrong| wrong.until)
            .map(|until| until.saturating_duration_since(now));
        let everybody = (self.recent.len() >= TRIES_PER_MINUTE as usize)
            .then(|| self.recent.first())
            .flatten()
            .map(|first| (*first + MINUTE).saturating_duration_since(now));
        own.max(everybody).filter(|wait| !wait.is_zero())
    }

    /// Counts a try as wrong before the host answers it. `false`: no answer.
    pub fn begin(&mut self, from: IpAddr, now: Instant) -> bool {
        if self.exhausted() || self.wait(from, now).is_some() {
            return false;
        }
        self.recent.push(now);
        self.wrong += 1;
        let wrong = self.addresses.entry(neighbour(from)).or_default();
        if wrong.until.take().is_some() {
            wrong.count = 0;
        }
        wrong.count += 1;
        if wrong.count >= WRONG_PER_ADDRESS {
            wrong.until = Some(now + WRONG_WAIT);
        }
        true
    }

    /// The try was right after all.
    pub fn right(&mut self, from: IpAddr) {
        self.wrong = self.wrong.saturating_sub(1);
        self.addresses.remove(&neighbour(from));
    }

    /// Whether the party has to lock.
    pub fn exhausted(&self) -> bool {
        self.wrong >= WRONG_IN_ALL
    }

    /// Another code: what was guessed about the old one is worth nothing.
    pub fn renewed(&mut self) {
        *self = Self {
            recent: std::mem::take(&mut self.recent),
            ..Self::default()
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn address(last: u8) -> IpAddr {
        IpAddr::from([192, 168, 0, last])
    }

    #[test]
    fn five_wrong_codes_and_an_address_waits() {
        let (mut guesses, start) = (Guesses::default(), Instant::now());
        for _ in 0..WRONG_PER_ADDRESS {
            assert!(guesses.begin(address(1), start));
        }
        assert!(!guesses.begin(address(1), start));
        assert_eq!(guesses.wait(address(1), start), Some(WRONG_WAIT));
        // Somebody else is not made to wait for it.
        assert!(guesses.begin(address(2), start));
        assert!(guesses.begin(address(1), start + WRONG_WAIT));
    }

    #[test]
    fn many_addresses_together_get_ten_tries_a_minute_and_twenty_in_all() {
        let (mut guesses, mut now) = (Guesses::default(), Instant::now());
        let mut tried = 0;
        let mut waited = Duration::ZERO;
        for round in 0..10_000_u32 {
            let from = IpAddr::from(Ipv6Addr::from_bits(u128::from(round) << 64));
            if guesses.begin(from, now) {
                tried += 1;
            } else if guesses.exhausted() {
                break;
            } else {
                now += Duration::from_secs(1);
                waited += Duration::from_secs(1);
            }
        }
        assert_eq!(tried, WRONG_IN_ALL);
        assert!(waited >= MINUTE);
        // Locked is locked, however long anybody waits.
        assert!(!guesses.begin(address(1), now + 100 * MINUTE));
        assert!(guesses.addresses.len() <= WRONG_IN_ALL as usize);
        guesses.renewed();
        assert!(guesses.begin(address(1), now + MINUTE));
    }

    #[test]
    fn a_right_code_is_no_guess() {
        let (mut guesses, mut now) = (Guesses::default(), Instant::now());
        for _ in 0..100 {
            assert!(guesses.begin(address(1), now));
            guesses.right(address(1));
            now += Duration::from_secs(10);
        }
        assert!(!guesses.exhausted());
    }

    #[test]
    fn one_machine_with_many_ipv6_addresses_is_one_neighbour() {
        let one: IpAddr = "fe80::1".parse().unwrap();
        let two: IpAddr = "fe80::ffff:2".parse().unwrap();
        assert_eq!(neighbour(one), neighbour(two));
        let mapped: IpAddr = "::ffff:192.168.0.1".parse().unwrap();
        assert_eq!(neighbour(mapped), address(1));
        assert!(neighbour("::1".parse().unwrap()).is_loopback());
    }
}
