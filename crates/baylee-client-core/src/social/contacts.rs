//! Friends, requests, blocks, groups and invites, as the gateway last said
//! (§10.1): a [`Snapshot`] makes them whole, the events after it change
//! them one at a time, and [`FriendsView`] sorts them into the drawer's
//! sections (§11.3).

use std::cmp::Ordering;

use baylee_protocol::social::{
    DraftInvite, Friend, FriendEvent, GroupEvent, GroupInfo, GroupInvite, InviteKind, Person,
    Place, Presence, Shown, Snapshot, SocialSettings, TableInvite,
};
use central_api::presence::Table;

use super::Door;
use super::invitation::{Invitation, Offer};
use super::text::clean_name;
use super::words::ChatPhrase;

/// Where an invite leads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Invited {
    /// A chair in this lobby game's waiting room.
    Join(String),
    /// This running lobby game, to watch it.
    Watch(String),
    /// A chair in this draft that still waits for players.
    Draft(String),
}

/// An invite to a table or a draft, as it is drawn and answered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeldInvite {
    /// The invite's id.
    pub id: String,
    /// Who invited.
    pub from: Person,
    /// The table's name, and what a draft opens where the name does not say.
    pub table: String,
    /// Where it leads.
    pub to: Invited,
    /// When it lapses, Unix milliseconds.
    pub expires_at: u64,
    /// What opens it. One a friend's message brought is none of the gateway's: it
    /// knows nothing of it and is told nothing.
    pub door: Door,
}

impl HeldInvite {
    /// A table's invite that arrived at `now_ms`.
    #[must_use]
    pub fn table(invite: TableInvite, now_ms: u64) -> Self {
        Self {
            door: Door::Invite(invite.id.clone()),
            id: invite.id,
            from: invite.from,
            table: clean_name(&invite.table.name),
            to: match invite.kind {
                InviteKind::Join => Invited::Join(invite.game),
                InviteKind::Watch => Invited::Watch(invite.game),
            },
            expires_at: now_ms + u64::from(invite.expires_in) * 1000,
        }
    }

    /// A draft's invite that arrived at `now_ms`.
    #[must_use]
    pub fn draft(invite: DraftInvite, now_ms: u64) -> Self {
        let name = clean_name(&invite.table.name);
        let opens = invite.opens.as_deref().map(clean_name);
        Self {
            door: Door::Invite(invite.id.clone()),
            id: invite.id,
            from: invite.from,
            table: match opens.filter(|opens| !opens.is_empty() && !name.contains(opens)) {
                Some(opens) => format!("{name} · {opens}"),
                None => name,
            },
            to: Invited::Draft(invite.draft),
            expires_at: now_ms + u64::from(invite.expires_in) * 1000,
        }
    }

    /// One the message `id` of `from` carried, good until `expires_at`.
    #[must_use]
    pub fn told(id: String, from: Person, to: &Invitation, expires_at: u64) -> Self {
        Self {
            id,
            from,
            table: to.name.clone(),
            to: match to.offer {
                Offer::Join => Invited::Join(to.id.clone()),
                Offer::Watch => Invited::Watch(to.id.clone()),
                Offer::Draft => Invited::Draft(to.id.clone()),
            },
            expires_at,
            door: match &to.key {
                Some(key) => Door::Key(key.clone()),
                None if to.locked => Door::Ask(to.name.clone()),
                None => Door::Open,
            },
        }
    }

    /// Whether the gateway holds it, and hears what becomes of it.
    #[must_use]
    pub const fn gateways(&self) -> bool {
        matches!(self.door, Door::Invite(_))
    }

    /// The sentence that asks: who invites, and to which table.
    #[must_use]
    pub const fn asks(&self) -> ChatPhrase {
        match self.to {
            Invited::Join(_) => ChatPhrase::ToastJoinInvite,
            Invited::Watch(_) => ChatPhrase::ToastWatchInvite,
            Invited::Draft(_) => ChatPhrase::ToastDraftInvite,
        }
    }
}

/// The social graph as this account sees it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Contacts {
    /// Friends, with their presence.
    pub friends: Vec<Friend>,
    /// Requests to this account.
    pub incoming: Vec<Person>,
    /// Requests from this account.
    pub outgoing: Vec<Person>,
    /// Accounts this one blocked.
    pub blocked: Vec<Person>,
    /// Groups this account is in, in the drawer's order (`/1`–`/9`).
    pub groups: Vec<GroupInfo>,
    /// Invites to groups.
    pub group_invites: Vec<GroupInvite>,
    /// Invites to tables and drafts.
    pub invites: Vec<HeldInvite>,
    /// The server-side settings.
    pub settings: SocialSettings,
}

impl Contacts {
    /// Everything from a snapshot; invites' countdowns start at `now_ms`.
    #[must_use]
    pub fn from_snapshot(snapshot: &Snapshot, now_ms: u64) -> Self {
        Self {
            friends: snapshot.friends.clone(),
            incoming: snapshot.incoming.clone(),
            outgoing: snapshot.outgoing.clone(),
            blocked: snapshot.blocked.clone(),
            groups: snapshot.groups.clone(),
            group_invites: snapshot.group_invites.clone(),
            invites: snapshot
                .invites
                .iter()
                .map(|invite| HeldInvite::table(invite.clone(), now_ms))
                .chain(
                    snapshot
                        .draft_invites
                        .iter()
                        .map(|invite| HeldInvite::draft(invite.clone(), now_ms)),
                )
                .collect(),
            settings: snapshot.settings,
        }
    }

    /// Everything from a snapshot, and what no snapshot knows: the invites friends'
    /// messages brought, as long as those are friends.
    pub fn renew(&mut self, snapshot: &Snapshot, now_ms: u64) {
        let before = std::mem::replace(self, Self::from_snapshot(snapshot, now_ms));
        let told = before.invites.into_iter().filter(|held| {
            let from = &held.from.tag;
            !held.gateways() && self.is_friend(from) && !self.is_blocked(from)
        });
        let told: Vec<HeldInvite> = told.collect();
        self.invites.extend(told);
    }

    /// The friend `tag`.
    #[must_use]
    pub fn friend(&self, tag: &str) -> Option<&Friend> {
        self.friends.iter().find(|f| f.person.tag == tag)
    }

    /// Whether `tag` is a friend.
    #[must_use]
    pub fn is_friend(&self, tag: &str) -> bool {
        self.friend(tag).is_some()
    }

    /// Whether this account blocked `tag`.
    #[must_use]
    pub fn is_blocked(&self, tag: &str) -> bool {
        self.blocked.iter().any(|p| p.tag == tag)
    }

    /// The group `id`.
    #[must_use]
    pub fn group(&self, id: &str) -> Option<&GroupInfo> {
        self.groups.iter().find(|g| g.id == id)
    }

    /// Friends shown as anything but offline.
    #[must_use]
    pub fn online_count(&self) -> usize {
        self.friends
            .iter()
            .filter(|f| f.presence.status != Shown::Offline)
            .count()
    }

    /// Whether anything waits for an answer: a request, a group invite or a
    /// table invite (the header button's dot).
    #[must_use]
    pub fn waiting(&self) -> bool {
        !self.incoming.is_empty() || !self.group_invites.is_empty() || !self.invites.is_empty()
    }

    /// A friend's presence changed.
    pub fn set_presence(&mut self, tag: &str, presence: Presence) {
        if let Some(friend) = self.friends.iter_mut().find(|f| f.person.tag == tag) {
            friend.presence = presence;
        }
    }

    /// A friend, request or block event (§8.2).
    pub fn friend_event(
        &mut self,
        event: FriendEvent,
        person: &Person,
        presence: Option<Presence>,
        now_ms: u64,
    ) {
        let tag = person.tag.as_str();
        let drop_from = |list: &mut Vec<Person>| list.retain(|p| p.tag != tag);
        match event {
            FriendEvent::RequestIn => {
                drop_from(&mut self.incoming);
                self.incoming.push(person.clone());
            }
            FriendEvent::RequestOut => {
                drop_from(&mut self.outgoing);
                self.outgoing.push(person.clone());
            }
            FriendEvent::Accepted => {
                drop_from(&mut self.incoming);
                drop_from(&mut self.outgoing);
                self.friends.retain(|f| f.person.tag != tag);
                self.friends.push(Friend {
                    person: person.clone(),
                    since: now_ms,
                    presence: presence.unwrap_or_else(Presence::offline),
                });
            }
            FriendEvent::Removed => {
                self.friends.retain(|f| f.person.tag != tag);
                self.invites.retain(|i| i.gateways() || i.from.tag != tag);
            }
            FriendEvent::RequestGone => {
                drop_from(&mut self.incoming);
                drop_from(&mut self.outgoing);
            }
            FriendEvent::Blocked => {
                self.friends.retain(|f| f.person.tag != tag);
                self.invites.retain(|i| i.gateways() || i.from.tag != tag);
                drop_from(&mut self.incoming);
                drop_from(&mut self.outgoing);
                drop_from(&mut self.blocked);
                self.blocked.push(person.clone());
            }
            FriendEvent::Unblocked => drop_from(&mut self.blocked),
        }
    }

    /// A group event (§8.2); `inviter` and `now_ms` date an invite.
    pub fn group_event(
        &mut self,
        event: GroupEvent,
        group: &GroupInfo,
        inviter: Option<&Person>,
        now_ms: u64,
    ) {
        match event {
            GroupEvent::Joined | GroupEvent::Updated => {
                self.group_invites.retain(|i| i.group != group.id);
                if let Some(old) = self.groups.iter_mut().find(|g| g.id == group.id) {
                    *old = group.clone();
                } else {
                    self.groups.push(group.clone());
                }
            }
            GroupEvent::Left | GroupEvent::Deleted => {
                self.groups.retain(|g| g.id != group.id);
                self.group_invites.retain(|i| i.group != group.id);
            }
            GroupEvent::InviteGone => self.group_invites.retain(|i| i.group != group.id),
            // Listed at once where the gateway names who invited (since
            // 29.10.2026); an older gateway's invite is listed by the next
            // snapshot, which carries its inviter.
            GroupEvent::Invited => {
                if let Some(inviter) = inviter {
                    self.group_invites.retain(|i| i.group != group.id);
                    self.group_invites.push(GroupInvite {
                        group: group.id.clone(),
                        name: group.name.clone(),
                        inviter: inviter.clone(),
                        at: now_ms,
                    });
                }
            }
        }
    }

    /// Drops invites past their time, and says which went.
    pub fn expire_invites(&mut self, now_ms: u64) -> Vec<String> {
        let (gone, kept) = std::mem::take(&mut self.invites)
            .into_iter()
            .partition(|i| i.expires_at <= now_ms);
        self.invites = kept;
        gone.into_iter().map(|i: HeldInvite| i.id).collect()
    }

    /// The drawer's sections.
    #[must_use]
    pub fn view(&self) -> FriendsView<'_> {
        let mut online: Vec<&Friend> = self
            .friends
            .iter()
            .filter(|f| f.presence.status != Shown::Offline)
            .collect();
        online.sort_by(|a, b| online_order(a, b));
        let mut offline: Vec<&Friend> = self
            .friends
            .iter()
            .filter(|f| f.presence.status == Shown::Offline)
            .collect();
        offline.sort_by(|a, b| name_order(&a.person, &b.person));
        FriendsView {
            incoming: &self.incoming,
            outgoing: &self.outgoing,
            online,
            groups: &self.groups,
            group_invites: &self.group_invites,
            offline,
            blocked: &self.blocked,
            invites: &self.invites,
        }
    }
}

/// The friends drawer's sections (§11.3), in drawing order: Requests,
/// Online, Groups, Offline, Blocked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FriendsView<'a> {
    /// Requests to this account.
    pub incoming: &'a [Person],
    /// Requests from this account ("sent", with Undo).
    pub outgoing: &'a [Person],
    /// Friends not offline: by status (online, away, do not disturb), then
    /// where (playing, waiting, lobby, elsewhere), then name.
    pub online: Vec<&'a Friend>,
    /// Groups, in `/1`–`/9` order.
    pub groups: &'a [GroupInfo],
    /// Invites to groups.
    pub group_invites: &'a [GroupInvite],
    /// Friends offline, by name (folded past 8 by default).
    pub offline: Vec<&'a Friend>,
    /// Blocked accounts.
    pub blocked: &'a [Person],
    /// Table invites waiting for an answer.
    pub invites: &'a [HeldInvite],
}

fn online_order(a: &Friend, b: &Friend) -> Ordering {
    status_rank(a.presence.status)
        .cmp(&status_rank(b.presence.status))
        .then_with(|| {
            place_rank(a.presence.place.as_ref()).cmp(&place_rank(b.presence.place.as_ref()))
        })
        .then_with(|| name_order(&a.person, &b.person))
}

fn status_rank(status: Shown) -> u8 {
    match status {
        Shown::Online => 0,
        Shown::Away => 1,
        Shown::Dnd => 2,
        Shown::Offline => 3,
    }
}

fn place_rank(place: Option<&Place>) -> u8 {
    match place {
        Some(Place::Playing { .. }) => 0,
        Some(Place::Room { .. }) => 1,
        Some(Place::Lobby) => 2,
        _ => 3,
    }
}

fn name_order(a: &Person, b: &Person) -> Ordering {
    a.handle
        .to_lowercase()
        .cmp(&b.handle.to_lowercase())
        .then_with(|| a.tag.cmp(&b.tag))
}

/// A friend Baylee Central shows, as the drawer draws it
/// (`docs/client/contacts.md` §"The contact status").
///
/// Central alone says whether a friend is shown and whether it is away.
/// Where it says the friend plays or sits at a table, the place is, in this
/// order:
///
/// - what the game gateway says of the same friend (`gateway`), if it names
///   a place of that kind: it runs the table and knows it best;
/// - the table the friend shares through Central (`shared`, already read
///   from its `table` frame), with its name, seats and how many are taken,
///   and the game to join or watch only when the table stands at `here`,
///   the gateway this client is signed in to (both canonical origins,
///   [`super::doing::origin_of`]); at another gateway it has the name and
///   nothing to join, and nothing is ever dialled for it;
/// - else a place with no name ([`place_name`]).
///
/// A shared table out of its bounds ([`Table::valid`]) is not used, and one
/// with an activity that names none is ignored.
#[must_use]
pub fn shown_by_central(
    central: central_api::presence::Shown,
    shared: Option<&Table>,
    here: Option<&str>,
    gateway: Option<&Presence>,
) -> Presence {
    use central_api::presence::Activity;
    let known = gateway
        .filter(|presence| presence.status != Shown::Offline)
        .and_then(|presence| presence.place.as_ref());
    let shared = shared.filter(|table| table.valid());
    // The game, only at this client's own gateway: elsewhere a friend's
    // table is a name, and nothing a press could reach.
    let game = shared
        .filter(|table| here == Some(table.origin.as_str()))
        .map(|table| table.game.clone());
    let name = shared.map_or_default(|table| table.name.clone());
    let place = match (central.activity, known) {
        (Some(Activity::Playing), Some(place @ Place::Playing { .. }))
        | (Some(Activity::Table), Some(place @ Place::Room { .. }))
        | (None, Some(place)) => place.clone(),
        (Some(Activity::Playing), _) => Place::Playing {
            game,
            name,
            seats: shared.map_or(0, |table| table.seats),
            running_secs: 0,
        },
        (Some(Activity::Table), _) => Place::Room {
            game,
            name,
            seats: shared.map_or(0, |table| table.seats),
            taken: shared.map_or(0, |table| table.taken),
            locked: false,
        },
        (None, None) => Place::Lobby,
    };
    Presence {
        status: if central.away {
            Shown::Away
        } else {
            Shown::Online
        },
        place: Some(place),
    }
}

/// The name of the table a place is at; `None` where it has none to give:
/// the lobby, the deck builder, a house game, and a game or a table that
/// Baylee Central told of without a shared table ([`shown_by_central`]).
#[must_use]
pub fn place_name(place: &Place) -> Option<&str> {
    match place {
        Place::Room { name, .. } | Place::Playing { name, .. } | Place::Watching { name, .. } => {
            Some(name.as_str()).filter(|name| !name.is_empty())
        }
        Place::Lobby | Place::Building | Place::House => None,
    }
}
