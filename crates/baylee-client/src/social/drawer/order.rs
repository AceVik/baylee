//! Order belongs to the view. A disappearing status can keep its dot for
//! eight seconds, but never its table, place or permission to visit.
use super::{ChatPhrase, DrawerPress, Invited, Lang, Shown, Visit, glyph, place_words, suggested};
use baylee_client_core::social::{Social, tag_of};
use baylee_protocol::social::{Conv, Person};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub(crate) enum Section {
    Requests,
    Table,
    Online,
    Offline,
    Groups,
    Recent,
    Blocked,
}

impl Section {
    pub(super) fn title(self) -> ChatPhrase {
        match self {
            Self::Requests => ChatPhrase::SectionRequests,
            Self::Table => ChatPhrase::PlaceAtTable,
            Self::Online => ChatPhrase::SectionOnline,
            Self::Offline => ChatPhrase::SectionOffline,
            Self::Groups => ChatPhrase::SectionGroups,
            Self::Recent => ChatPhrase::RecentPlayers,
            Self::Blocked => ChatPhrase::SectionBlocked,
        }
    }

    fn folded(self, count: usize) -> bool {
        matches!(self, Self::Recent | Self::Blocked) || (self == Self::Offline && count >= 10)
    }
}

#[derive(Default, Debug)]
pub(crate) struct Navigation {
    pub(super) folds: BTreeMap<Section, bool>,
    pub(super) cursor: Option<(String, DrawerPress)>,
    pub(super) step: i32,
    pub(super) open: bool,
}

impl Navigation {
    pub(crate) fn walk(&mut self, down: bool) {
        self.step = if down { 1 } else { -1 };
    }
    pub(crate) fn take(&mut self) -> bool {
        self.open = self.cursor.is_some();
        self.open
    }
}

#[derive(Default)]
pub(super) struct Presence {
    // The last public dot, and when its absence was first seen.
    seen: BTreeMap<String, (Shown, Option<f64>)>,
    /// Who was at a table when that was last known.
    seated: BTreeSet<String>,
}

impl Presence {
    pub(super) fn uncertain(&self) -> bool {
        self.seen.values().any(|(_, lost)| lost.is_some())
    }

    pub(super) fn due(&self, now: f64) -> bool {
        self.seen
            .values()
            .any(|(_, lost)| lost.is_some_and(|at| now >= at + 8.))
    }

    fn status(&mut self, tag: &str, status: Shown, now: f64) -> Shown {
        if status != Shown::Offline {
            self.seen.insert(tag.to_string(), (status, None));
            return status;
        }
        if let Some((before, lost)) = self.seen.get_mut(tag) {
            let at = *lost.get_or_insert(now);
            if now < at + 8. {
                return *before;
            }
            self.seen.remove(tag);
        }
        status
    }

    /// Whether they are at a table: as `place` says, and as it was while
    /// that is not `known`.
    fn at_a_table(&mut self, tag: &str, known: bool, place: Option<&super::Place>) -> bool {
        use super::Place::{Playing, Room};
        if !known {
            return self.seated.contains(tag);
        }
        let seated = matches!(place, Some(Playing { .. } | Room { .. }));
        if seated {
            self.seated.insert(tag.to_owned());
        } else {
            self.seated.remove(tag);
        }
        seated
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Action(pub char, pub ChatPhrase, pub DrawerPress);

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Contact {
    pub key: String,
    pub who: Option<Person>,
    pub title: String,
    pub detail: String,
    /// What they do, as the sign before the words.
    pub mark: Option<char>,
    pub status: Option<Shown>,
    pub open: Option<DrawerPress>,
    pub actions: [Option<Action>; 3],
    pub unread: u32,
}

impl Contact {
    fn person(p: &Person, detail: String) -> Self {
        Self {
            key: p.tag.clone(),
            who: Some(p.clone()),
            title: crate::social::rows::short_name(&p.handle),
            detail,
            mark: None,
            open: Some(DrawerPress::Whisper(p.tag.clone())),
            status: None,
            actions: [None, None, None],
            unread: 0,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Line {
    Heading(Section, usize, bool),
    Row(Box<Contact>),
    Empty(String),
}

impl Line {
    pub(super) fn key(&self) -> String {
        match self {
            Self::Heading(section, ..) => format!("section:{section:?}"),
            Self::Row(c) => c.key.clone(),
            Self::Empty(text) => format!("empty:{text}"),
        }
    }

    pub(super) fn height(&self) -> f32 {
        match self {
            Self::Heading(..) => {
                if super::touch() {
                    40.
                } else {
                    32.
                }
            }
            Self::Row(_) => super::ROW_PITCH,
            Self::Empty(_) => 128.,
        }
    }
}

pub(super) struct View<'a> {
    pub machine: &'a Social,
    pub lobby: Option<&'a crate::LobbyState>,
    pub table: bool,
    pub turn: Option<u32>,
    pub lang: Lang,
    pub now: f64,
}

/// The sign for what somebody does; none for who merely is here.
fn sign(status: Shown, place: Option<&super::Place>) -> Option<char> {
    match place {
        Some(super::Place::Playing { .. }) => Some(glyph::LAYERS),
        Some(super::Place::Room { .. }) => Some(glyph::CHAIR),
        Some(super::Place::Watching { .. }) => Some(glyph::EYE),
        _ if status == Shown::Away => Some(glyph::MOON),
        _ => None,
    }
}

fn pair(yes: DrawerPress, no: DrawerPress) -> [Option<Action>; 3] {
    [
        Some(Action(glyph::CHECK, ChatPhrase::Accept, yes)),
        Some(Action(glyph::CLOSE, ChatPhrase::Decline, no)),
        None,
    ]
}

impl View<'_> {
    pub(super) fn activity(
        &self,
        status: Shown,
        place: Option<&super::Place>,
        tag: &str,
    ) -> String {
        use baylee_client_core::lobby::{play::table_format, shelf::format_label};
        let Some(super::Place::Playing {
            game: Some(game), ..
        }) = place
        else {
            return place_words(status, place, self.lang);
        };
        let current = self
            .machine
            .table()
            .filter(|t| self.table && t.playing && t.game == *game && t.seats(tag, None));
        let format = current.and_then(|t| t.format.as_deref()).or_else(|| {
            let listing = self
                .lobby?
                .lobby
                .games()
                .iter()
                .find(|row| row.id == *game && !row.locked && row.state == "playing")?;
            table_format(listing)
        });
        let Some(format) = format else {
            return place_words(status, place, self.lang);
        };
        let name = format_label(self.lang, format);
        let activity = if let Some(turn) = current.and(self.turn) {
            ChatPhrase::ContactPlayingTurn.fill(self.lang, &[&name, &turn.to_string()])
        } else {
            ChatPhrase::PlacePlaying.fill(self.lang, &[&name])
        };
        match status {
            Shown::Away => format!("{} · {activity}", ChatPhrase::StatusAway.text(self.lang)),
            Shown::Dnd => format!("{} · {activity}", ChatPhrase::StatusDnd.text(self.lang)),
            _ => activity,
        }
    }

    #[allow(clippy::too_many_lines)]
    pub(super) fn lines(
        &self,
        find: &str,
        folds: &BTreeMap<Section, bool>,
        presence: &mut Presence,
    ) -> Vec<Line> {
        let m = self.machine;
        let lang = self.lang;
        let f = m.friends();
        let mut sections = BTreeMap::<Section, Vec<Contact>>::new();
        let mut lines = Vec::new();
        let text = find.trim();
        let needle = text.to_lowercase();
        let me = m.me();
        let known = |tag: &str| {
            tag == me.tag
                || m.contacts().is_blocked(tag)
                || m.contacts().is_friend(tag)
                || f.incoming.iter().chain(f.outgoing).any(|p| p.tag == tag)
        };
        if !me.guest
            && let Some(tag) = tag_of(text)
            && !text.starts_with('#')
            && !known(tag)
        {
            let p = Person {
                tag: tag.into(),
                handle: text.into(),
                guest: false,
            };
            let mut c = Contact::person(&p, ChatPhrase::RequestHandle.text(lang).into());
            c.key = format!("add:{tag}");
            c.title = p.handle;
            c.open = Some(DrawerPress::Add(text.into()));
            c.actions[0] = Some(Action(
                glyph::USER_PLUS,
                ChatPhrase::RequestHandle,
                DrawerPress::Add(text.into()),
            ));
            lines.push(Line::Row(Box::new(c)));
        }
        let requests = sections.entry(Section::Requests).or_default();
        for p in f.incoming {
            let mut c = Contact::person(p, ChatPhrase::ContactIncoming.text(lang).into());
            c.actions = pair(
                DrawerPress::Accept(p.tag.clone()),
                DrawerPress::Decline(p.tag.clone()),
            );
            requests.push(c);
        }
        for p in f.outgoing {
            let mut c = Contact::person(p, ChatPhrase::ContactSent.text(lang).into());
            c.actions[0] = Some(Action(
                glyph::UNDO,
                ChatPhrase::Withdraw,
                DrawerPress::Cancel(p.tag.clone()),
            ));
            requests.push(c);
        }
        for i in f.invites {
            let mut c = Contact::person(&i.from, i.asks().fill(lang, &[&i.from.handle, &i.table]));
            c.key = format!("invite:{}", i.id);
            let label = if matches!(i.to, Invited::Watch(_)) {
                ChatPhrase::WatchButton
            } else {
                ChatPhrase::JoinButton
            };
            c.actions = [
                Some(Action(
                    glyph::PLAY,
                    label,
                    DrawerPress::AnswerInvite(i.id.clone(), true),
                )),
                Some(Action(
                    glyph::CLOSE,
                    ChatPhrase::NotNow,
                    DrawerPress::AnswerInvite(i.id.clone(), false),
                )),
                None,
            ];
            requests.push(c);
        }
        for i in f.group_invites {
            let mut c = Contact::person(
                &i.inviter,
                ChatPhrase::GroupInviteFrom.fill(lang, &[&i.name, &i.inviter.handle]),
            );
            c.key = format!("join:{}", i.group);
            c.actions = pair(
                DrawerPress::JoinGroup(i.group.clone()),
                DrawerPress::DeclineGroup(i.group.clone()),
            );
            requests.push(c);
        }
        let tags: BTreeSet<_> = m
            .contacts()
            .friends
            .iter()
            .map(|f| f.person.tag.as_str())
            .collect();
        presence.seen.retain(|tag, _| tags.contains(tag.as_str()));
        presence.seated.retain(|tag| tags.contains(tag.as_str()));
        for friend in f.online.iter().chain(&f.offline) {
            let p = &friend.person;
            let tag = &p.tag;
            let actual = friend.presence.status;
            let status = presence.status(tag, actual, self.now);
            let detail = if status == Shown::Offline {
                String::new()
            } else if status == actual {
                self.activity(status, friend.presence.place.as_ref(), tag)
            } else {
                match status {
                    Shown::Dnd => ChatPhrase::StatusDnd,
                    Shown::Away => ChatPhrase::StatusAway,
                    _ => ChatPhrase::StatusOnline,
                }
                .text(lang)
                .into()
            };
            let mut c = Contact::person(p, detail);
            c.title = crate::social::rows::short_name(&m.shown_name(p));
            c.status = Some(status);
            let place = (status == actual && status != Shown::Offline)
                .then_some(friend.presence.place.as_ref())
                .flatten();
            c.mark = sign(status, place);
            c.unread = Conv::dm(&me.tag, tag)
                .and_then(|id| m.conversation(&id))
                .map_or(0, |c| c.unread);
            c.actions[0] = Some(Action(
                glyph::CHAT,
                ChatPhrase::WhisperButton,
                DrawerPress::Whisper(tag.clone()),
            ));
            c.actions[1] = Visit::offered(m, tag, self.lobby, self.table)
                .map(|v| Action(v.icon(), v.label(), DrawerPress::Visit(v)))
                .or_else(|| {
                    (actual != Shown::Offline && m.has_a_chair_to_offer()).then(|| {
                        Action(
                            glyph::PLUS,
                            ChatPhrase::InviteToTable,
                            DrawerPress::InviteToTable(tag.clone()),
                        )
                    })
                });
            c.actions[2] = Some(Action(
                glyph::MORE,
                ChatPhrase::ContactOptions,
                DrawerPress::More(tag.clone()),
            ));
            let section = if status == Shown::Offline {
                Section::Offline
            } else if presence.at_a_table(tag, status == actual, place) {
                Section::Table
            } else {
                Section::Online
            };
            sections.entry(section).or_default().push(c);
        }
        if !me.guest {
            for g in f.groups {
                let id = g.id.clone();
                let unread = m
                    .conversation(&Conv::Group { id: id.clone() })
                    .map_or(0, |c| c.unread);
                sections.entry(Section::Groups).or_default().push(Contact {
                    key: format!("grp:{id}"),
                    title: g.name.clone(),
                    who: None,
                    status: None,
                    mark: None,
                    open: Some(DrawerPress::OpenGroup(id.clone())),
                    detail: format!("{} · {}", ChatPhrase::Members.text(lang), g.members.len()),
                    actions: [
                        None,
                        None,
                        Some(Action(
                            glyph::MORE,
                            ChatPhrase::ContactOptions,
                            DrawerPress::GroupMore(id),
                        )),
                    ],
                    unread,
                });
            }
            for p in suggested(m) {
                let who = Person {
                    tag: p.tag.clone(),
                    handle: p.handle.clone(),
                    guest: p.guest,
                };
                let under = if p.guest {
                    ChatPhrase::CardGuest.text(lang).to_owned()
                } else {
                    baylee_client_core::social::card::played_since(
                        lang,
                        p.at,
                        crate::social::now_ms(),
                    )
                };
                let mut c = Contact::person(&who, under);
                if !p.guest {
                    c.actions[0] = Some(Action(
                        glyph::USER_PLUS,
                        ChatPhrase::AddFriendButton,
                        DrawerPress::AddRecent(p.handle.clone()),
                    ));
                }
                sections.entry(Section::Recent).or_default().push(c);
            }
        }
        for p in f.blocked {
            let mut c = Contact::person(p, ChatPhrase::SectionBlocked.text(lang).into());
            c.open = None;
            c.actions[0] = Some(Action(
                glyph::UNDO,
                ChatPhrase::UnblockButton,
                DrawerPress::Unblock(p.tag.clone()),
            ));
            sections.entry(Section::Blocked).or_default().push(c);
        }
        for (section, mut contacts) in sections {
            if !needle.is_empty() {
                contacts.retain(|c| {
                    c.title.to_lowercase().contains(&needle)
                        || c.who
                            .as_ref()
                            .is_some_and(|p| p.handle.to_lowercase().contains(&needle))
                });
            }
            if contacts.is_empty() {
                continue;
            }
            let count = contacts.len();
            let fold = needle.is_empty()
                && folds
                    .get(&section)
                    .copied()
                    .unwrap_or_else(|| section.folded(count));
            lines.push(Line::Heading(section, count, fold));
            if !fold {
                lines.extend(contacts.into_iter().map(|c| Line::Row(Box::new(c))));
            }
        }
        if lines.is_empty() {
            lines.push(Line::Empty(text.into()));
        }
        lines
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn absence_needs_eight_uninterrupted_seconds() {
        let mut p = Presence::default();
        assert_eq!(p.status("a", Shown::Offline, 0.), Shown::Offline);
        assert_eq!(p.status("a", Shown::Online, 1.), Shown::Online);
        assert_eq!(p.status("a", Shown::Offline, 2.), Shown::Online);
        assert_eq!(p.status("a", Shown::Away, 9.99), Shown::Away);
        assert_eq!(p.status("a", Shown::Offline, 10.), Shown::Away);
        assert!(!p.due(17.99));
        assert!(p.due(18.));
        assert_eq!(p.status("a", Shown::Offline, 18.), Shown::Offline);
        assert_eq!(p.status("a", Shown::Online, 18.1), Shown::Online);
    }

    #[test]
    fn folding_thresholds() {
        assert!(!Section::Offline.folded(9));
        assert!(Section::Offline.folded(10));
        assert!(Section::Blocked.folded(1) && Section::Recent.folded(1));
        assert!(!Section::Online.folded(500));
    }

    /// A connection that is lost for a moment moves nobody to another group.
    #[test]
    fn who_sat_at_a_table_stays_in_its_group_while_nothing_is_known() {
        let playing = super::super::Place::Playing {
            game: None,
            name: String::new(),
            seats: 2,
            running_secs: 0,
        };
        let mut p = Presence::default();
        assert!(!p.at_a_table("a", false, None));
        assert!(p.at_a_table("a", true, Some(&playing)));
        assert!(p.at_a_table("a", false, None));
        assert!(!p.at_a_table("a", true, Some(&super::super::Place::Lobby)));
        assert!(!p.at_a_table("a", false, None));
    }

    #[test]
    fn a_sign_says_what_somebody_does_and_none_that_they_are_here() {
        use super::super::Place;
        let waiting = Place::Room {
            game: None,
            name: String::new(),
            seats: 4,
            taken: 2,
            locked: false,
        };
        assert_eq!(sign(Shown::Online, Some(&waiting)), Some(glyph::CHAIR));
        assert_eq!(sign(Shown::Away, Some(&waiting)), Some(glyph::CHAIR));
        assert_eq!(sign(Shown::Away, Some(&Place::Lobby)), Some(glyph::MOON));
        assert_eq!(sign(Shown::Online, Some(&Place::Lobby)), None);
        assert_eq!(sign(Shown::Offline, None), None);
    }
}
