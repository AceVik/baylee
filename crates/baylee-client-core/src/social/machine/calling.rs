//! The letters of a call: sealed for a friend's devices and opened from
//! them, as a message is (`docs/client/calls.md`). What stands in one is
//! `baylee-call`'s affair.
//!
//! Who somebody is in a call rests on these letters alone, since each holds
//! the fingerprint the line's encryption is checked against. So a friend the
//! player verified by hand calls and is called only with the devices that
//! were verified.

use baylee_protocol::social as wire;
use central_api::call::Signal;

#[allow(clippy::wildcard_imports)] // the machine's own vocabulary
use super::*;
use crate::social::keys;
use crate::social::sealing::{KIND_CALL, uuid_ms, uuid_v7};

/// How many letters' ids are remembered. One that comes again is not heard.
const HEARD: usize = 256;
/// How many of friends' devices are remembered that only their letters named.
const CALLERS: usize = 32;

/// What calls need to remember; never stored.
#[derive(Default)]
pub(super) struct Calling {
    heard: VecDeque<String>,
    callers: VecDeque<(String, CachedDevice)>,
}

/// Why nobody can be called.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CannotCall {
    /// Calls are for friends.
    NoFriend,
    /// Their devices are being asked for.
    Asking,
    /// The player verified them by hand, and they have another device now.
    Verify,
    /// They have no device that chats.
    NoDevice,
}

/// A letter that came and opened.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CallLetter {
    /// Who wrote it.
    pub tag: String,
    /// On which device.
    pub device: String,
    /// What it says.
    pub letter: Vec<u8>,
}

impl Social {
    /// The devices a friend is called on. Those not known are asked for, and
    /// asked for again after [`Social::devices_changed`].
    ///
    /// # Errors
    /// Why they cannot be called, or not yet.
    pub fn callable(
        &mut self,
        tag: &str,
        now_ms: u64,
        out: &mut Vec<Effect>,
    ) -> Result<Vec<String>, CannotCall> {
        self.last_now = self.last_now.max(now_ms);
        if !self.contacts.is_friend(tag) || self.contacts.is_blocked(tag) {
            return Err(CannotCall::NoFriend);
        }
        if !self.keys_fresh(tag) {
            self.request_keys(&[tag.to_owned()], out);
            return Err(CannotCall::Asking);
        }
        let Some(contact) = self.state.keys.get(tag) else {
            return Err(CannotCall::Asking);
        };
        if contact.requires_confirmation {
            return Err(CannotCall::Verify);
        }
        if contact.devices.is_empty() {
            return Err(CannotCall::NoDevice);
        }
        Ok(contact.devices.iter().map(|d| d.id.clone()).collect())
    }

    /// Central says that a friend's devices are others than those a letter
    /// was sealed for.
    pub fn devices_changed(&mut self, tag: &str) {
        self.stale.insert(tag.to_owned());
    }

    /// The name of the conversation with somebody, as Central knows it.
    #[must_use]
    pub fn call_conversation(&self, tag: &str) -> Option<String> {
        Some(Conv::dm(&self.me.tag, tag)?.to_string())
    }

    /// Seals a letter for some of a friend's devices: their conversation and
    /// the envelope. `None` if it cannot be, or may not.
    pub fn seal_signal(
        &self,
        tag: &str,
        devices: &[String],
        letter: &[u8],
        now_ms: u64,
        rng: &mut dyn Entropy,
    ) -> Option<(String, wire::Sealed)> {
        let may = self.contacts.is_friend(tag) && !self.contacts.is_blocked(tag);
        if !may || devices.is_empty() {
            return None;
        }
        let known: Vec<CachedDevice> = devices
            .iter()
            .map(|id| self.caller(tag, id))
            .collect::<Option<_>>()?;
        let conv = Conv::dm(&self.me.tag, tag)?.to_string();
        let now = self.service_time(now_ms);
        let id = uuid_v7(now, rng);
        let from = (self.me.tag.as_str(), self.device.device_id());
        let hdr = sealing::header_of(KIND_CALL, &id, &conv, from, now);
        let to: Vec<&CachedDevice> = known.iter().collect();
        let sealed = sealing::seal_signal(&self.device, &hdr, letter, &to, rng).ok()?;
        Some((conv, sealed))
    }

    /// Opens a letter that Central handed on. `None` for whatever is not
    /// from a friend, not for this device, old, or there already.
    pub fn open_signal(&mut self, signal: &Signal, now_ms: u64) -> Option<CallLetter> {
        let tag = format!("{:04x}", signal.sender.tag);
        let friend = self.contacts.is_friend(&tag) && !self.contacts.is_blocked(&tag);
        if !friend || tag == self.me.tag {
            return None;
        }
        let device = self.caller(&tag, &signal.device.id).or_else(|| {
            // Central's directory names it, as with any other key. Only what
            // the player verified by hand asks for more than its word.
            let listed = serde_json::to_value(&signal.device).ok()?;
            let listed = keys::check(&tag, &serde_json::from_value(listed).ok()?)?;
            let by_hand = self.state.keys.get(&tag).is_some_and(ContactKeys::by_hand);
            (!by_hand).then_some(listed)
        })?;
        let wrap = signal
            .sealed
            .wraps
            .iter()
            .find(|wrap| wrap.device == self.device.device_id())?;
        let sealed = &signal.sealed;
        let delivered = wire::Delivered {
            hdr: sealed.hdr.clone(),
            n: sealed.n.clone(),
            ct: sealed.ct.clone(),
            epk: sealed.epk.clone(),
            sig: sealed.sig.clone(),
            k: wrap.k.clone(),
        };
        let from = wire::Sender {
            tag: tag.clone(),
            handle: String::new(),
            device: device.id.clone(),
            guest: false,
        };
        let conv = Conv::dm(&self.me.tag, &tag)?.to_string();
        let decoded = Decoded::of_kind(KIND_CALL, &conv, &from, &delivered).ok()?;
        let opened = decoded.plain(&self.device, &device).ok()?;
        let header = &decoded.header;
        let late = self.service_time(now_ms).abs_diff(header.ts);
        if late > AHEAD_MS
            || uuid_ms(&header.id).is_none()
            || self.calling.heard.contains(&header.id)
        {
            return None;
        }
        keep(&mut self.calling.heard, header.id.clone(), HEARD);
        if self.caller(&tag, &device.id).is_none() {
            let caller = (tag.clone(), device.clone());
            keep(&mut self.calling.callers, caller, CALLERS);
        }
        Some(CallLetter {
            tag,
            device: device.id,
            letter: opened.body.to_vec(),
        })
    }

    /// A friend's device that may take part in a call.
    fn caller(&self, tag: &str, id: &str) -> Option<CachedDevice> {
        if let Some((device, trusted)) = self.known_device(tag, id) {
            return trusted.then_some(device);
        }
        let by_hand = self.state.keys.get(tag).is_some_and(ContactKeys::by_hand);
        let mut callers = self.calling.callers.iter();
        let named = callers.find(|(of, device)| of == tag && device.id == id);
        named.filter(|_| !by_hand).map(|(_, device)| device.clone())
    }
}

fn keep<T>(all: &mut VecDeque<T>, one: T, most: usize) {
    if all.len() >= most {
        all.pop_front();
    }
    all.push_back(one);
}
