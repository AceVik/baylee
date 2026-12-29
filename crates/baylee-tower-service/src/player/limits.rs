//! Fixed, bounded admission counters. Arbitrary bearers allocate no entries, and an
//! address allocates one only while everybody together still has a request left.
use super::Failure;
use axum::http::HeaderMap;
use std::{
    collections::BTreeMap,
    net::{IpAddr, Ipv6Addr},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use uuid::Uuid;

/// Requests a second, of everybody together and of one address.
const ALL: u16 = 64;
const EACH: u16 = 32;
/// How many requests of one address are read at once, of the sixteen there are.
pub(super) const ASKING: u16 = 4;
/// How many page sockets of one address may wait for their ticket, of the sixty-four:
/// a household or a school comes from one IPv4 address.
pub(super) const WAITING: u16 = 8;

/// Whose request it is: the last address in the last `X-Forwarded-For`, which the
/// proxy in front wrote and nobody before it. The service listens on this machine
/// alone (`bootstrap::config`), so nobody comes around that proxy. `None` without
/// the header: a program of this machine, which only the common limits hold.
///
/// An IPv6 address counts by its /64, which one line usually has whole, and by the /48
/// around that ([`counted`]).
pub(super) fn caller(headers: &HeaderMap) -> Result<Option<IpAddr>, Failure> {
    let Some(line) = headers.get_all("x-forwarded-for").iter().next_back() else {
        return Ok(None);
    };
    let last = line.to_str().ok().and_then(|line| line.rsplit(',').next());
    let address: IpAddr = last
        .and_then(|last| last.trim().parse().ok())
        .ok_or(Failure::Invalid)?;
    Ok(Some(match address.to_canonical() {
        IpAddr::V6(address) => first(address, 64),
        address @ IpAddr::V4(_) => address,
    }))
}

fn first(address: Ipv6Addr, bits: u32) -> IpAddr {
    Ipv6Addr::from_bits(address.to_bits() & (u128::MAX << (128 - bits))).into()
}

/// Who is counted: an address (`false`), or the IPv6 /48 around it (`true`), which a
/// subscriber often has whole.
type Counted = (IpAddr, bool);

fn counted(from: IpAddr) -> impl Iterator<Item = Counted> {
    let block = match from {
        IpAddr::V6(address) => Some((first(address, 48), true)),
        IpAddr::V4(_) => None,
    };
    std::iter::once((from, false)).chain(block)
}

/// Whether `from` and what is around it still have one of the `each` an address gets.
/// A /48 gets half as much again, for whole streets can lie in one.
fn has_left(counts: &BTreeMap<Counted, u16>, from: IpAddr, each: u16) -> bool {
    counted(from).all(|of| {
        let most = if of.1 { each + each / 2 } else { each };
        counts.get(&of).is_none_or(|count| *count < most)
    })
}

/// What each address has open. An entry goes with the last thing it counts, and what
/// is open is bounded by the semaphore a place is taken beside.
#[derive(Clone)]
pub(super) struct Places {
    each: u16,
    open: Arc<Mutex<BTreeMap<Counted, u16>>>,
}

/// One of the few places of an address, free again when dropped.
pub(super) struct Held(Option<(Places, IpAddr)>);

impl Places {
    /// So many for each address.
    pub(super) fn new(each: u16) -> Self {
        Self {
            each,
            open: Arc::default(),
        }
    }

    pub(super) fn take(&self, from: Option<IpAddr>) -> Result<Held, Failure> {
        let Some(from) = from else {
            return Ok(Held(None));
        };
        let mut open = self.open.lock().map_err(|_| Failure::Unavailable)?;
        if !has_left(&open, from, self.each) {
            return Err(Failure::Busy);
        }
        for of in counted(from) {
            *open.entry(of).or_default() += 1;
        }
        Ok(Held(Some((self.clone(), from))))
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        if let Some((places, from)) = self.0.take()
            && let Ok(mut open) = places.open.lock()
        {
            for of in counted(from) {
                if let Some(count) = open.get_mut(&of) {
                    *count -= 1;
                    if *count == 0 {
                        open.remove(&of);
                    }
                }
            }
        }
    }
}

pub(super) struct Limits {
    global: Window,
    /// Of the second `global` counts.
    addresses: BTreeMap<Counted, u16>,
    accounts: BTreeMap<Uuid, Window>,
    swept: Instant,
}

struct Window {
    since: Instant,
    used: u16,
}
impl Window {
    fn admit(&mut self, now: Instant, length: Duration, maximum: u16) -> bool {
        if now.saturating_duration_since(self.since) >= length {
            self.since = now;
            self.used = 0;
        }
        if self.used >= maximum {
            return false;
        }
        self.used += 1;
        true
    }
}

impl Limits {
    pub(super) fn new() -> Self {
        let now = Instant::now();
        Self {
            global: Window {
                since: now,
                used: 0,
            },
            addresses: BTreeMap::new(),
            accounts: BTreeMap::new(),
            swept: now,
        }
    }
    /// One request of `from`. What an address asks beyond its own part takes nothing
    /// from the others.
    pub(super) fn request(&mut self, from: Option<IpAddr>, now: Instant) -> bool {
        const SECOND: Duration = Duration::from_secs(1);
        if now.saturating_duration_since(self.global.since) >= SECOND {
            self.addresses.clear();
        } else if self.global.used >= ALL {
            return false;
        }
        if let Some(from) = from {
            if !has_left(&self.addresses, from, EACH) {
                return false;
            }
            for of in counted(from) {
                *self.addresses.entry(of).or_default() += 1;
            }
        }
        self.global.admit(now, SECOND, ALL)
    }
    pub(super) fn account(&mut self, account: Uuid, now: Instant) -> bool {
        let length = Duration::from_secs(60);
        if !self.accounts.contains_key(&account) && self.accounts.len() >= 4096 {
            if now.saturating_duration_since(self.swept) >= Duration::from_secs(1) {
                self.accounts
                    .retain(|_, window| now.saturating_duration_since(window.since) < length);
                self.swept = now;
            }
            if self.accounts.len() >= 4096 {
                return false;
            }
        }
        self.accounts
            .entry(account)
            .or_insert(Window {
                since: now,
                used: 0,
            })
            .admit(now, length, 120)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn token_refresh_does_not_reset_account_budget_or_grow_an_unbounded_map() {
        let mut limits = Limits::new();
        let now = Instant::now();
        let account = Uuid::now_v7();
        for _ in 0..120 {
            assert!(limits.account(account, now));
        }
        assert!(!limits.account(account, now));
        for _ in 1..4096 {
            assert!(limits.account(Uuid::now_v7(), now));
        }
        assert!(!limits.account(Uuid::now_v7(), now));
        assert!(limits.account(account, now + Duration::from_secs(60)));
        assert!(limits.account(Uuid::now_v7(), now + Duration::from_secs(61)));
        assert_eq!(limits.accounts.len(), 2);
        for _ in 0..64 {
            assert!(limits.request(None, now));
        }
        assert!(!limits.request(None, now));
        assert!(limits.request(None, now + Duration::from_secs(1)));
    }

    fn at(address: &str) -> IpAddr {
        address.parse().unwrap()
    }

    #[test]
    fn one_address_leaves_the_others_their_requests() {
        let mut limits = Limits::new();
        let mut now = Instant::now();
        for _ in 0..2 {
            let loud = (0..1000).filter(|_| limits.request(Some(at("192.0.2.1")), now));
            assert_eq!(loud.count(), 32);
            for quiet in 2..6 {
                let quiet = Some(at(&format!("192.0.2.{quiet}")));
                assert!((0..8).all(|_| limits.request(quiet, now)), "{quiet:?}");
            }
            // The sixty-four are gone, and nobody after them leaves an entry.
            assert!(!limits.request(Some(at("192.0.2.9")), now));
            assert_eq!(limits.addresses.len(), 5);
            now += Duration::from_secs(1);
        }
    }

    /// Whoever has a whole /48 has 65,536 addresses to ask from.
    #[test]
    fn a_whole_48_is_counted_too() {
        let of = |line: u16| Some(at(&format!("2001:db8:1:{line:x}::")));
        let mut limits = Limits::new();
        let now = Instant::now();
        let loud = (0..1000).filter(|line| limits.request(of(*line), now));
        assert_eq!(loud.count(), 48);
        assert!((0..16).all(|_| limits.request(Some(at("2001:db8:2::")), now)));

        let places = Places::new(WAITING);
        let held: Vec<_> = (0..1000)
            .filter_map(|line| places.take(of(line)).ok())
            .collect();
        assert_eq!(held.len(), 12);
        assert!(places.take(Some(at("2001:db8:2::"))).is_ok());
        drop(held);
        // Its first /64 has the same beginning as the /48 itself.
        let held: Vec<_> = (0..99).filter_map(|_| places.take(of(0)).ok()).collect();
        assert_eq!(held.len(), 8);
        drop(held);
        assert!(places.open.lock().unwrap().is_empty());
    }

    #[test]
    fn a_place_of_an_address_is_free_again_and_leaves_nothing() {
        let places = Places::new(4);
        let one = Some(at("192.0.2.1"));
        let mut held: Vec<_> = (0..4).map(|_| places.take(one).ok().unwrap()).collect();
        assert!(places.take(one).is_err());
        assert!(places.take(Some(at("192.0.2.2"))).is_ok());
        assert!((0..99).all(|_| places.take(None).is_ok()));
        held.pop();
        held.push(places.take(one).ok().unwrap());
        assert!(places.take(one).is_err());
        drop(held);
        assert!(places.open.lock().unwrap().is_empty());
    }

    /// A stranger may send the header too: the proxy sets its own in its place, or
    /// writes behind it.
    #[test]
    fn a_caller_is_who_the_proxy_says() {
        let of = |lines: &[&str]| {
            let mut headers = HeaderMap::new();
            for line in lines {
                headers.append("x-forwarded-for", line.parse().unwrap());
            }
            caller(&headers)
        };
        assert_eq!(of(&[]), Ok(None));
        assert_eq!(of(&["192.0.2.1"]), Ok(Some(at("192.0.2.1"))));
        assert_eq!(of(&["::ffff:192.0.2.1"]), Ok(Some(at("192.0.2.1"))));
        assert_eq!(of(&["198.51.100.7, 192.0.2.1"]), Ok(Some(at("192.0.2.1"))));
        assert_eq!(
            of(&["198.51.100.7", "192.0.2.1"]),
            Ok(Some(at("192.0.2.1")))
        );
        assert_eq!(
            of(&["2001:db8:1:2:3:4:5:6"]),
            Ok(Some(at("2001:db8:1:2::")))
        );
        for wrong in ["", "unknown", "192.0.2.1:443", "192.0.2.1,"] {
            assert_eq!(of(&[wrong]), Err(Failure::Invalid), "{wrong:?}");
        }
    }
}
