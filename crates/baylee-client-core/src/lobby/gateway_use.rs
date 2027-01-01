//! How often each saved gateway has been used here, and which of them last.
//!
//! Kept in the client's own settings file and never sent anywhere: it is a
//! fact about this device, and nobody else's business. A use is a sign-in
//! that worked, or a guest the gateway handed out. Asking an address about
//! itself, choosing it and pointing at it are not uses: "last" is where the
//! player actually went, not where they looked.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// One gateway's uses.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct GatewayUse {
    /// How many sign-ins worked there.
    #[serde(default)]
    pub count: u32,
    /// When the last one was, as a place in the order of all uses on this
    /// device (see [`GatewayUses::record`]), not as a time: two sign-ins only
    /// need to say which came later, and a count cannot be wrong about that
    /// the way a clock can.
    #[serde(default)]
    pub last: u64,
}

/// Every saved gateway's uses, by address.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(transparent)]
pub struct GatewayUses(pub BTreeMap<String, GatewayUse>);

impl GatewayUses {
    /// Counts one use of an address.
    pub fn record(&mut self, address: &str) {
        let next = self.0.values().map(|u| u.last).max().unwrap_or(0) + 1;
        let entry = self.0.entry(address.to_string()).or_default();
        entry.count = entry.count.saturating_add(1);
        entry.last = next;
    }

    /// Counts the uses kept under a former address of the live gateway as
    /// uses of [`PINNED`](super::gateway_list::PINNED): the counts add up,
    /// the later use stays the last. Running it again changes nothing.
    pub fn moved(&mut self) {
        use super::gateway_list::{moved, pinned};
        let pinned = pinned();
        let former: Vec<String> = self
            .0
            .keys()
            .filter(|key| key.as_str() != pinned && moved(key) == pinned)
            .cloned()
            .collect();
        for key in former {
            if let Some(old) = self.0.remove(&key) {
                let entry = self.0.entry(pinned.to_string()).or_default();
                entry.count = entry.count.saturating_add(old.count);
                entry.last = entry.last.max(old.last);
            }
        }
    }

    /// Forgets an address, when it leaves the list.
    pub fn forget(&mut self, address: &str) {
        self.0.remove(address);
    }

    /// One address's uses; none for an address never used.
    #[must_use]
    pub fn of(&self, address: &str) -> GatewayUse {
        self.0.get(address).copied().unwrap_or_default()
    }

    /// The one of `addresses` that was used last; none when none ever was.
    #[must_use]
    pub fn latest<'a>(&self, addresses: &'a [String]) -> Option<&'a String> {
        addresses
            .iter()
            .filter(|address| self.of(address).count > 0)
            // The later in the list never wins a tie: a file from before
            // uses had an order says 0 for all of them.
            .rev()
            .max_by_key(|address| (self.of(address).last, self.of(address).count))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_latest_is_the_one_signed_in_to_last_of_those_listed() {
        let list = ["https://a", "https://b", "https://c"].map(str::to_owned);
        let mut uses = GatewayUses::default();
        assert_eq!(uses.latest(&list), None);
        for address in ["https://b", "https://b", "https://c", "https://gone"] {
            uses.record(address);
        }
        assert_eq!(uses.latest(&list), Some(&list[2]), "not the most used");
        uses.record("https://b");
        assert_eq!(uses.latest(&list), Some(&list[1]));
        assert_eq!(uses.latest(&list[..1]), None);
    }

    #[test]
    fn a_settings_file_from_before_counts_every_gateway_as_unused() {
        let uses: GatewayUses = serde_json::from_str("{}").expect("an empty map");
        assert_eq!(uses.of("https://anything"), GatewayUse::default());
        let partial: GatewayUses =
            serde_json::from_str(r#"{"https://a":{"count":3}}"#).expect("a use without a last");
        assert_eq!(partial.of("https://a"), GatewayUse { count: 3, last: 0 });
        let list = ["https://b", "https://a"].map(str::to_owned);
        assert_eq!(partial.latest(&list), Some(&list[1]));
    }

    #[test]
    fn a_forgotten_gateway_starts_again_from_nothing() {
        let mut uses = GatewayUses::default();
        uses.record("https://a");
        uses.record("https://a");
        uses.forget("https://a");
        assert_eq!(uses.of("https://a"), GatewayUse::default());
        uses.record("https://a");
        assert_eq!(uses.of("https://a").count, 1);
    }
}
