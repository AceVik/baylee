//! Notices: everything that wants the player's attention without being
//! asked, in one system (owner, 22.12.2026). A chat message, a request, an
//! invitation, news of their table, a ranked game found and an update are
//! each one [`Kind`] with one [`Level`], stand in one [`Lane`], and are
//! grouped by what they are [`About`]: three messages of one friend are one
//! notice that counts to three.
//!
//! The lane never speaks into a decision. While the player owes the table an
//! answer it stands back, and what arrives waits until they are done, unless
//! it is one of the few that cannot ([`About::cannot_wait`]). What was read,
//! answered or taken back meanwhile never shows at all.
//!
//! Pure: the clock, the question and what is read come in as arguments.

use serde::{Deserialize, Serialize};

use crate::i18n::Phrase;
use crate::social::ConvId;

#[cfg(test)]
mod tests;

/// What a notice is of, as the settings list them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Kind {
    /// A whisper, or a line that names the player.
    Personal,
    /// A line in one of their groups.
    Groups,
    /// A line at their table.
    TableChat,
    /// Somebody asks to be their friend, or said yes.
    FriendRequests,
    /// A friend signed in.
    FriendOnline,
    /// An invitation to a table or a group.
    Invitations,
    /// Somebody sat down at their waiting table, left it, or it filled.
    MyTable,
    /// Their ranked search found a game.
    Ranked,
    /// A new version of Baylee.
    Updates,
}

impl Kind {
    /// Every kind, in the settings' order.
    pub const ALL: [Self; 9] = [
        Self::Personal,
        Self::Groups,
        Self::TableChat,
        Self::FriendRequests,
        Self::FriendOnline,
        Self::Invitations,
        Self::MyTable,
        Self::Ranked,
        Self::Updates,
    ];

    /// What its settings row says.
    #[must_use]
    pub const fn name(self) -> Phrase {
        match self {
            Self::Personal => Phrase::NoticePersonal,
            Self::Groups => Phrase::NoticeGroups,
            Self::TableChat => Phrase::NoticeTableChat,
            Self::FriendRequests => Phrase::NoticeFriendRequests,
            Self::FriendOnline => Phrase::NoticeFriendOnline,
            Self::Invitations => Phrase::NoticeInvitations,
            Self::MyTable => Phrase::NoticeMyTable,
            Self::Ranked => Phrase::NoticeRanked,
            Self::Updates => Phrase::NoticeUpdates,
        }
    }

    /// The levels it can have. A game found is never kept from the player,
    /// who would lose it by default; an update makes no sound.
    #[must_use]
    pub const fn levels(self) -> &'static [Level] {
        match self {
            Self::Ranked => &[Level::Silent, Level::Sound],
            Self::Updates => &[Level::Off, Level::Silent],
            _ => &Level::ALL,
        }
    }
}

/// How loud a kind is. Off is not lost: the list and the counts still say
/// it, it only never comes up by itself.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Level {
    /// Only counted and listed.
    Off,
    /// Shown.
    #[default]
    Silent,
    /// Shown, with its sound.
    Sound,
}

impl Level {
    /// Every level, quietest first.
    pub const ALL: [Self; 3] = [Self::Off, Self::Silent, Self::Sound];

    /// Whether a notice of it comes up by itself.
    #[must_use]
    pub const fn shows(self) -> bool {
        !matches!(self, Self::Off)
    }

    /// Whether it sounds.
    #[must_use]
    pub const fn sounds(self) -> bool {
        matches!(self, Self::Sound)
    }
}

/// The level of each kind, as the account keeps them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Levels {
    /// [`Kind::Personal`].
    pub personal: Level,
    /// [`Kind::Groups`].
    pub groups: Level,
    /// [`Kind::TableChat`].
    pub table_chat: Level,
    /// [`Kind::FriendRequests`].
    pub friend_requests: Level,
    /// [`Kind::FriendOnline`].
    pub friend_online: Level,
    /// [`Kind::Invitations`].
    pub invitations: Level,
    /// [`Kind::MyTable`].
    pub my_table: Level,
    /// [`Kind::Ranked`].
    pub ranked: Level,
    /// [`Kind::Updates`].
    pub updates: Level,
}

impl Default for Levels {
    fn default() -> Self {
        Self {
            personal: Level::Sound,
            groups: Level::Sound,
            table_chat: Level::Silent,
            friend_requests: Level::Sound,
            friend_online: Level::Off,
            invitations: Level::Sound,
            my_table: Level::Silent,
            ranked: Level::Sound,
            updates: Level::Silent,
        }
    }
}

impl Levels {
    /// The level of `kind`, held to those it can have.
    #[must_use]
    pub fn of(&self, kind: Kind) -> Level {
        let level = match kind {
            Kind::Personal => self.personal,
            Kind::Groups => self.groups,
            Kind::TableChat => self.table_chat,
            Kind::FriendRequests => self.friend_requests,
            Kind::FriendOnline => self.friend_online,
            Kind::Invitations => self.invitations,
            Kind::MyTable => self.my_table,
            Kind::Ranked => self.ranked,
            Kind::Updates => self.updates,
        };
        if kind.levels().contains(&level) {
            level
        } else {
            Level::Silent
        }
    }

    /// Sets the level of `kind`.
    pub fn set(&mut self, kind: Kind, level: Level) {
        *match kind {
            Kind::Personal => &mut self.personal,
            Kind::Groups => &mut self.groups,
            Kind::TableChat => &mut self.table_chat,
            Kind::FriendRequests => &mut self.friend_requests,
            Kind::FriendOnline => &mut self.friend_online,
            Kind::Invitations => &mut self.invitations,
            Kind::MyTable => &mut self.my_table,
            Kind::Ranked => &mut self.ranked,
            Kind::Updates => &mut self.updates,
        } = level;
    }
}

/// What a notice is about: what it is grouped by, and where a press on it
/// leads.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum About {
    /// A conversation.
    Chat(ConvId),
    /// The friend request of this tag.
    FriendRequest(String),
    /// The invitation to the group with this id.
    GroupInvite(String),
    /// The table invitation with this id.
    TableInvite(String),
    /// People, with nothing to answer: a friend signed in, a request
    /// accepted.
    People,
    /// Their own devices: one was added.
    Devices,
    /// The player's own waiting table.
    MyTable,
    /// The ranked game found.
    Ranked,
    /// A newer version of the client.
    Update,
    /// The answer to something the player just did: a report sent.
    Answer,
    /// Something went wrong, or was refused.
    Trouble,
    /// What the gateway's administration says: to everybody, or to the table
    /// the player sits at.
    Administration {
        /// The id of what it said.
        id: String,
        /// Whether it is over before the player has played on: a line to
        /// their table, a warning, a maintenance.
        urgent: bool,
    },
}

impl About {
    /// Whether it may come up while the player owes the table a decision, or
    /// has a sheet in front of them: a ranked game found starts without
    /// them, trouble may be about the very answer they are giving, and what
    /// the administration has to say at once is of the next minutes.
    #[must_use]
    pub const fn cannot_wait(&self) -> bool {
        matches!(
            self,
            Self::Ranked | Self::Trouble | Self::Administration { urgent: true, .. }
        )
    }
}

/// How long a notice stands by itself.
pub const STANDS: f32 = 12.0;

/// One notice in the lane.
#[derive(Clone, Debug, PartialEq)]
pub struct Item<T> {
    /// Its number, which a press names: never its place.
    pub id: u64,
    /// What it is about.
    pub about: About,
    /// How many came about that since it came up.
    pub count: u32,
    /// The newest of them.
    pub what: T,
    /// It asks something and stands until that is answered.
    pub asks: bool,
    /// The seconds it has left, counted only while it can be seen.
    left: f32,
}

/// The lane's notices, newest first.
#[derive(Clone, Debug)]
pub struct Lane<T> {
    items: Vec<Item<T>>,
    next: u64,
}

impl<T> Default for Lane<T> {
    fn default() -> Self {
        Self {
            items: Vec::new(),
            next: 0,
        }
    }
}

impl<T> Lane<T> {
    /// How many the lane keeps at once: the oldest that asks nothing goes.
    pub const KEPT: usize = 6;

    /// Files a notice. One about the same thing takes the place of the one
    /// before it and counts on; its time starts again.
    pub fn file(&mut self, about: About, what: T, asks: bool) {
        let before = self.items.iter().position(|i| i.about == about);
        let (id, count) = if let Some(old) = before.map(|at| self.items.remove(at)) {
            (old.id, old.count + 1)
        } else {
            self.next += 1;
            (self.next, 1)
        };
        self.items.insert(
            0,
            Item {
                id,
                about,
                count,
                what,
                asks,
                left: STANDS,
            },
        );
        while self.items.len() > Self::KEPT {
            let gone = self
                .items
                .iter()
                .rposition(|i| !i.asks)
                .unwrap_or(self.items.len() - 1);
            self.items.remove(gone);
        }
    }

    /// One frame of `dt` seconds. While the lane is `held` (the player owes
    /// the table a decision, or a sheet covers it) only what cannot wait
    /// ages, and of that only the first `most`, which there is room for:
    /// nothing runs out unseen.
    pub fn step(&mut self, dt: f32, held: bool, most: usize) {
        let seen = self
            .items
            .iter_mut()
            .filter(|item| !held || item.about.cannot_wait())
            .take(most);
        for item in seen {
            if !item.asks {
                item.left -= dt;
            }
        }
        self.items.retain(|i| i.left > 0.0);
    }

    /// Takes away what is about something that is read, answered or taken
    /// back, wherever that happened.
    pub fn settle(&mut self, settled: impl Fn(&Item<T>) -> bool) {
        self.items.retain(|i| !settled(i));
    }

    /// Takes away the notice `id`, and answers it.
    pub fn take(&mut self, id: u64) -> Option<Item<T>> {
        let at = self.items.iter().position(|i| i.id == id)?;
        Some(self.items.remove(at))
    }

    /// What can be seen, newest first; while the lane is `held` only what
    /// cannot wait.
    pub fn up(&self, held: bool) -> impl Iterator<Item = &Item<T>> {
        self.items
            .iter()
            .filter(move |i| !held || i.about.cannot_wait())
    }

    /// Whether nothing stands or waits.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}
