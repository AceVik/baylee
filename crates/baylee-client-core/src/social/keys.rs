//! Whose devices this client encrypts to (§4.1, §4.4, §4.5): the key cache,
//! with each contact's verified set of identity keys and the differences a
//! refetch finds.
//!
//! The rule of trust (`docs/protocol/social.md` §"Friends and chat"): the
//! directory of the service that keeps an account says which devices the
//! account has. A contact the player never verified by hand is written to
//! and read under whatever it says now, and the conversation notes a change.
//! A contact verified by hand is written to again only once the player has
//! agreed to the change; reading goes on, marked. A key is never taken from
//! the message it signs, and a directory that says less than before (an
//! account left out, an empty list, a damaged row) takes nothing back.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use baylee_protocol::social::{AccountKeys, DeviceKey, valid_device_id};
use baylee_seal::b64::url;

/// One device of a contact, as fetched and checked.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CachedDevice {
    /// Its id ([`baylee_seal::device_id`] of `ik`).
    pub id: String,
    /// Its identity key.
    pub ik: [u8; 32],
    /// Its key-agreement key.
    pub dk: [u8; 32],
    /// Its OS family (`macOS`, `Windows`).
    pub label: String,
    /// When it was added, Unix milliseconds.
    pub added_at: u64,
}

/// One account's devices, as last fetched.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContactKeys {
    /// The handle the gateway named with them.
    pub handle: String,
    /// The devices, in the gateway's order.
    pub devices: Vec<CachedDevice>,
    /// When this client first saw keys for the account.
    pub first_seen: u64,
    /// The identity keys at the moment the player marked the account
    /// verified, sorted; the account is verified only while its current
    /// set equals this (§4.4). It outlives a change, so an account once
    /// verified asks again until the player agrees to its new keys.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub verified_iks: Option<Vec<[u8; 32]>>,
    /// The account was verified by hand and has a device now that was not:
    /// sends wait until the player agrees. Never set for any other account
    /// ([`KeyCache::heal`]). Clients up to 0.5.2 set it for every change and
    /// read a missing one as set, so it is always written.
    #[serde(default = "missing_means_held")]
    pub requires_confirmation: bool,
    /// The devices whose messages open without a mark: for an account
    /// verified by hand the ones it was verified with, for any other every
    /// one the directory has listed, so that what an older device sent still
    /// opens (the newest [`KEPT_PINS`]). Missing in the oldest states.
    #[serde(default)]
    pub pinned_devices: Option<Vec<CachedDevice>>,
}

/// How many devices of one account are remembered for what they sent.
const KEPT_PINS: usize = 16;

const fn missing_means_held() -> bool {
    true
}

impl ContactKeys {
    /// The current identity keys, sorted.
    #[must_use]
    pub fn iks(&self) -> Vec<[u8; 32]> {
        let mut iks: Vec<[u8; 32]> = self.devices.iter().map(|d| d.ik).collect();
        iks.sort_unstable();
        iks
    }

    /// Whether the player verified exactly the devices there are now.
    #[must_use]
    pub fn verified(&self) -> bool {
        !self.requires_confirmation && self.verified_iks.as_ref().is_some_and(|v| *v == self.iks())
    }

    /// Identity and agreement keys in canonical order, binding a confirmation to
    /// the exact snapshot shown by the safety sheet, including signed DK rotation.
    #[must_use]
    pub fn public_keys(&self) -> Vec<([u8; 32], [u8; 32])> {
        let mut keys: Vec<_> = self.devices.iter().map(|d| (d.ik, d.dk)).collect();
        keys.sort_unstable();
        keys
    }

    /// The device named `id`.
    #[must_use]
    pub fn device(&self, id: &str) -> Option<&CachedDevice> {
        self.devices.iter().find(|d| d.id == id)
    }

    /// Whether the player ever verified this account by hand and did not take
    /// it back.
    #[must_use]
    pub fn by_hand(&self) -> bool {
        self.verified_iks.is_some()
    }

    /// The device `id` as one whose messages open without a mark, including
    /// one the directory no longer lists.
    #[must_use]
    pub fn pinned_device(&self, id: &str) -> Option<&CachedDevice> {
        self.pinned_devices
            .as_ref()
            .unwrap_or(&self.devices)
            .iter()
            .find(|d| d.id == id)
    }

    fn pins(&self, device: &CachedDevice) -> bool {
        self.pinned_device(&device.id)
            .is_some_and(|pinned| pinned.same_keys(device))
    }

    /// Puts the barrier and the pins as the rule of trust has them for the
    /// devices there are now.
    fn settle(&mut self) {
        if self.by_hand() {
            let pins = self.pinned_devices.take().unwrap_or_else(|| {
                let verified = self.verified_iks.as_deref().unwrap_or_default();
                let known = self.devices.iter();
                known
                    .filter(|device| verified.contains(&device.ik))
                    .cloned()
                    .collect()
            });
            self.pinned_devices = Some(pins);
            self.requires_confirmation = !self.devices.iter().all(|device| self.pins(device));
            return;
        }
        let mut pins = self.pinned_devices.take().unwrap_or_default();
        pins.retain(|old| !self.devices.iter().any(|device| device.id == old.id));
        pins.extend(self.devices.iter().cloned());
        let spare = pins.len().saturating_sub(KEPT_PINS);
        self.pinned_devices = Some(pins.split_off(spare));
        self.requires_confirmation = false;
    }
}

impl CachedDevice {
    fn same_keys(&self, other: &Self) -> bool {
        self.id == other.id && self.ik == other.ik && self.dk == other.dk
    }
}

/// What a refetch found changed for one account.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KeyDiff {
    /// The account's tag.
    pub tag: String,
    /// Devices it has now that it hadn't.
    pub added: Vec<CachedDevice>,
    /// Devices it had that it hasn't now.
    pub removed: Vec<CachedDevice>,
    /// Whether the account had no device before: these are its first, which
    /// is no change.
    pub first: bool,
    /// Whether the account was verified before the change.
    pub was_verified: bool,
    /// How many devices the fetch dropped because their statement did not
    /// check (§4.1): a row from under an older tag, a damaged one, or a
    /// gateway that lies. Nothing is ever sealed for them.
    pub refused: usize,
}

impl KeyDiff {
    /// Whether anything changed that a conversation should be told of.
    #[must_use]
    pub fn changed(&self) -> bool {
        !self.first && (!self.added.is_empty() || !self.removed.is_empty())
    }
}

/// The key cache: tag to devices.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeyCache {
    accounts: BTreeMap<String, ContactKeys>,
}

impl KeyCache {
    /// The account `tag`'s keys, if fetched.
    #[must_use]
    pub fn get(&self, tag: &str) -> Option<&ContactKeys> {
        self.accounts.get(tag)
    }

    /// Whether `tag`'s keys were fetched.
    #[must_use]
    pub fn has(&self, tag: &str) -> bool {
        self.accounts.contains_key(tag)
    }

    /// Every cached tag.
    pub fn tags(&self) -> impl Iterator<Item = &str> {
        self.accounts.keys().map(String::as_str)
    }

    /// Puts every account a state from before this rule holds under it: no
    /// barrier where nobody verified by hand, whatever an older client noted.
    pub fn heal(&mut self) {
        for contact in self.accounts.values_mut() {
            contact.settle();
        }
    }

    /// Takes one account's fetched keys: each device's statement is checked
    /// against `tag` and its id against its key ([`baylee_seal::verify_device`],
    /// [`baylee_seal::device_id`]). A device that fails is left out and
    /// counted, and the others stand: leaving it out gives a directory that
    /// lies no more than not listing it would. A list longer than an account
    /// may have, or one naming a device twice, is refused whole.
    pub fn take(&mut self, keys: &AccountKeys, now_ms: u64) -> KeyDiff {
        let mut refused = 0;
        let devices: Vec<CachedDevice> = keys
            .devices
            .iter()
            .filter_map(|d| {
                let checked = check(&keys.tag, d);
                refused += usize::from(checked.is_none());
                checked
            })
            .collect();
        let unique: BTreeSet<_> = devices.iter().map(|device| &device.id).collect();
        if devices.len() > baylee_protocol::social::MAX_DEVICES || unique.len() != devices.len() {
            return KeyDiff {
                tag: keys.tag.clone(),
                first: !self.lists(&keys.tag),
                was_verified: self.get(&keys.tag).is_some_and(ContactKeys::verified),
                refused: keys.devices.len(),
                ..KeyDiff::default()
            };
        }
        let contact = self
            .accounts
            .entry(keys.tag.clone())
            .or_insert_with(|| ContactKeys {
                first_seen: now_ms,
                pinned_devices: Some(Vec::new()),
                ..ContactKeys::default()
            });
        let was_verified = contact.verified();
        // An account seen before it had any device that has one now is no
        // change: there was nothing to change.
        let pins = contact.pinned_devices.as_deref();
        let first = contact.devices.is_empty() && pins.unwrap_or_default().is_empty();
        let known = |list: &[CachedDevice], device: &CachedDevice| {
            list.iter().any(|other| other.same_keys(device))
        };
        let added: Vec<_> = devices
            .iter()
            .filter(|device| !known(&contact.devices, device))
            .cloned()
            .collect();
        let removed: Vec<_> = contact
            .devices
            .iter()
            .filter(|old| !known(&devices, old))
            .cloned()
            .collect();
        contact.handle = super::text::clean_name(&keys.handle);
        contact.devices = devices;
        contact.settle();
        KeyDiff {
            tag: keys.tag.clone(),
            added,
            removed,
            first,
            was_verified,
            refused,
        }
    }

    /// Whether `tag` is known to have a device.
    #[must_use]
    pub fn lists(&self, tag: &str) -> bool {
        self.get(tag).is_some_and(|keys| !keys.devices.is_empty())
    }

    /// The tags known to have no device at all.
    pub fn without_devices(&self) -> impl Iterator<Item = &str> {
        self.accounts
            .iter()
            .filter(|(_, keys)| keys.devices.is_empty())
            .map(|(tag, _)| tag.as_str())
    }

    /// Holds `tag` here to what the player verified by hand in `account`, the
    /// directory of the service that keeps the account: a gateway that lists
    /// another device for it is asked about like any other change.
    pub fn hold_to(&mut self, tag: &str, account: &ContactKeys) {
        if let Some(contact) = self.accounts.get_mut(tag)
            && account.by_hand()
        {
            contact.verified_iks.clone_from(&account.verified_iks);
            contact.pinned_devices.clone_from(&account.pinned_devices);
            contact.settle();
        }
    }

    /// [`Self::hold_to`] for everybody `account` has verified by hand.
    pub fn hold_to_all(&mut self, account: &Self) {
        for (tag, contact) in &account.accounts {
            self.hold_to(tag, contact);
        }
    }

    /// Verifies exactly the displayed public keys; stale, empty and unknown sets
    /// are refused. A later directory change cannot inherit this confirmation.
    pub fn verify(&mut self, tag: &str, expected: &[([u8; 32], [u8; 32])]) -> bool {
        match self.accounts.get_mut(tag) {
            Some(contact) if !expected.is_empty() && contact.public_keys() == expected => {
                contact.verified_iks = Some(contact.iks());
                contact.pinned_devices = Some(contact.devices.clone());
                contact.settle();
                true
            }
            _ => false,
        }
    }

    /// Drops `tag`'s verification: it is a contact like any other again.
    pub fn unverify(&mut self, tag: &str) {
        if let Some(contact) = self.accounts.get_mut(tag) {
            contact.verified_iks = None;
            contact.settle();
        }
    }

    /// The player agrees to go on with exactly the devices shown, without
    /// comparing: sends go again and the account is no longer verified. A
    /// set that changed since is refused.
    pub fn accept(&mut self, tag: &str, expected: &[([u8; 32], [u8; 32])]) -> bool {
        let shown = self.accounts.get(tag);
        if expected.is_empty() || shown.is_none_or(|contact| contact.public_keys() != expected) {
            return false;
        }
        self.unverify(tag);
        true
    }

    /// Explicitly resets `tag`'s trust history. Only a deliberate user-requested
    /// reset may call this; fetch/refusal/retry paths must preserve existing pins.
    pub fn forget(&mut self, tag: &str) {
        self.accounts.remove(tag);
    }
}

/// One fetched device, checked: its keys decode, its id is its key's, and
/// its statement for `tag` verifies.
pub(super) fn check(tag: &str, device: &DeviceKey) -> Option<CachedDevice> {
    let ik: [u8; 32] = url::decode_array(&device.ik).ok()?;
    let dk: [u8; 32] = url::decode_array(&device.dk).ok()?;
    let dsig: [u8; 64] = url::decode_array(&device.dsig).ok()?;
    if !valid_device_id(&device.id) || baylee_seal::device_id(&ik) != device.id {
        return None;
    }
    baylee_seal::verify_device(tag, &ik, &dk, &dsig).ok()?;
    Some(CachedDevice {
        id: device.id.clone(),
        ik,
        dk,
        label: super::text::clean_name(&device.label)
            .chars()
            .take(baylee_protocol::social::MAX_DEVICE_LABEL)
            .collect(),
        added_at: device.added_at,
    })
}

/// A device id as the devices list shows it: four groups of four.
#[must_use]
pub fn grouped_id(id: &str) -> String {
    id.as_bytes()
        .chunks(4)
        .map(|c| String::from_utf8_lossy(c).into_owned())
        .collect::<Vec<_>>()
        .join(" ")
}
