//! An invitation to a table or a draft as a friend's message carries it
//! (`docs/accounts/central-chat-sync.md` §"Inviting a friend to a
//! table").
//!
//! Baylee Central keeps friendships and game gateways do not, so a gateway cannot
//! tell whom a player may invite. The invitation is therefore a private message: only
//! a friend's counts, and only for ten minutes from when it was written.
//!
//! It is a pointer. The gateway it names is compared with the one the reader is signed
//! in to and never dialled, and the lobby's own join decides who sits down.

use super::doing::{origin_of, plain};
use baylee_protocol::social::{TABLE_INVITE_SECS, valid_uuid};
use central_api::presence::Table;
use serde::{Deserialize, Serialize};
use zeroize::Zeroize as _;

/// How long one stands, in milliseconds: as long as a gateway's own.
pub(super) const STANDS_MS: u64 = TABLE_INVITE_SECS as u64 * 1000;

/// The longest password a gateway takes, in bytes (its `door::LONGEST`).
const LONGEST_KEY: usize = 128;

/// A table's password on its way to a friend. It is not shown and not logged, and it
/// goes when what holds it does.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Key(String);

impl Key {
    /// `password`, or `None` for a table without one.
    #[must_use]
    pub fn of(password: &str) -> Option<Self> {
        (!password.is_empty()).then(|| Self(password.to_owned()))
    }

    /// For the request that sits its reader down.
    #[must_use]
    pub fn password(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Debug for Key {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Key(…)")
    }
}

impl Drop for Key {
    fn drop(&mut self) {
        self.0.zeroize();
    }
}

/// What the invited player may do there.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Offer {
    /// Take a chair in a waiting room.
    Join,
    /// Watch a running game.
    Watch,
    /// Take a chair in a waiting draft.
    Draft,
}

/// Where a friend is invited to.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Invitation {
    /// The gateway, spelled as [`origin_of`] does.
    pub origin: String,
    /// The table's or the draft's id there.
    pub id: String,
    /// Its name.
    pub name: String,
    /// What is offered.
    pub offer: Offer,
    /// Whether it asks for a password.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub locked: bool,
    /// That password, when the inviter's client knows it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<Key>,
}

impl Invitation {
    /// One to the table or draft `id` at `gateway`; `None` where the gateway's address
    /// has no origin or the id is none.
    #[must_use]
    pub fn new(
        gateway: &str,
        id: &str,
        name: &str,
        offer: Offer,
        locked: bool,
        key: Option<Key>,
    ) -> Option<Self> {
        let made = Self {
            origin: origin_of(gateway)?,
            id: id.to_owned(),
            name: plain(name, Table::MAX_NAME_CHARS),
            offer,
            locked,
            key: key.filter(|_| locked),
        };
        made.valid().then_some(made)
    }

    /// Whether every part is within its bounds. Nothing else of a message is read.
    pub(super) fn valid(&self) -> bool {
        self.origin.len() <= Table::MAX_ORIGIN
            && origin_of(&self.origin).as_ref() == Some(&self.origin)
            && valid_uuid(&self.id)
            && plain(&self.name, Table::MAX_NAME_CHARS) == self.name
            && self
                .key
                .as_ref()
                .is_none_or(|key| self.locked && (1..=LONGEST_KEY).contains(&key.0.len()))
    }

    /// What an older client shows, which knows no such message.
    pub(super) fn words(&self) -> String {
        format!("Table invitation · {}", self.name)
    }

    /// The host a player knows the gateway by.
    #[must_use]
    pub fn host(&self) -> &str {
        self.origin
            .split_once("://")
            .map_or(self.origin.as_str(), |(_, host)| host)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: &str = "01a2c30e-5b6e-73f4-a2d4-ccb7d21b4d50";

    fn invitation(key: Option<Key>) -> Invitation {
        let gateway = "https://Play.example.org/";
        Invitation::new(
            gateway,
            ID,
            " Friday\u{202e} ",
            Offer::Join,
            key.is_some(),
            key,
        )
        .unwrap()
    }

    #[test]
    fn it_names_the_gateway_by_its_origin_and_the_table_in_plain_words() {
        let made = invitation(None);
        assert_eq!(made.origin, "https://play.example.org");
        assert_eq!(made.host(), "play.example.org");
        assert_eq!(made.name, "Friday");
        assert!(!made.locked);
        let at = |gateway, id| Invitation::new(gateway, id, "a", Offer::Join, false, None);
        assert!(at("https://a.example", ID).is_some());
        assert!(at("nowhere", ID).is_none());
        assert!(at("https://a.example", "../x").is_none());
    }

    #[test]
    fn a_strangers_shape_is_no_invitation() {
        let good = serde_json::to_value(invitation(Key::of("pw"))).unwrap();
        let read = |change: &dyn Fn(&mut serde_json::Value)| {
            let mut value = good.clone();
            change(&mut value);
            serde_json::from_value::<Invitation>(value).is_ok_and(|read| read.valid())
        };
        assert!(read(&|_| {}));
        assert!(!read(&|v| v["origin"] = "https://play.example.org/x".into()));
        assert!(!read(&|v| v["origin"] = "javascript:1".into()));
        assert!(!read(&|v| v["id"] = "1".into()));
        assert!(!read(&|v| v["name"] = "a\nb".into()));
        assert!(!read(&|v| v["name"] = "a".repeat(65).into()));
        assert!(!read(&|v| v["key"] = "".into()));
        assert!(!read(&|v| v["key"] = "a".repeat(129).into()));
        assert!(!read(&|v| v["locked"] = false.into()));
        assert!(!read(&|v| v["offer"] = "host".into()));
    }

    #[test]
    fn a_password_is_never_written_out() {
        let made = invitation(Key::of("hunter2"));
        assert!(!format!("{made:?} {:#?}", made.key).contains("hunter2"));
        assert!(!made.words().contains("hunter2"));
        assert_eq!(made.key.unwrap().password(), "hunter2");
    }
}
