//! What a room holds a deck to: the formats its host admits, whose bans hold
//! for each, and whether they must be kept or only warn.
//!
//! One deck is held to one format. Which one is decided by what everybody at
//! the table reads anyway (the format its player gave the deck, its sizes, the
//! host's order), never by what is wrong with its cards: a host who could
//! move a private deck to another format by editing a list would read its
//! cards off that ([`View::hold`]).

use super::{LobbyGame, RoomList};
use baylee_cards::formats::{DeckSize, FREEFORM, admitted, same_format};
use baylee_cardtext::{BansFrom, FormatTerms, HeldList, TableTerms};
use baylee_core::preset::RoomSetup;
use uuid::Uuid;

/// What a room holds a deck to. The default asks nothing of its own: every
/// deck may sit down and is told what its format has against it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RoomRules {
    /// The formats admitted, in the host's order. None leaves it to the
    /// room's setup.
    pub formats: Vec<Admitted>,
    /// The bans of every format that names none of its own.
    pub bans: Bans,
    /// Whether a deck that breaks them is turned away; else it is warned.
    pub strict: bool,
}

/// One format a room admits.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Admitted {
    /// Scryfall's key.
    pub format: String,
    /// Its bans, where they are not the room's.
    pub bans: Option<Bans>,
    /// The format's official list where its own bans must be kept: a start
    /// freezes the version the decks passed, and the table may read it.
    pub official: Option<RoomList>,
}

/// Whose bans hold.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Bans {
    /// The format's own.
    #[default]
    Format,
    /// Nobody's: the format's size and pool alone.
    None,
    /// A list's, in their place.
    List(RoomList),
}

/// The bans one deck is held to.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Hold<'a> {
    /// The format's own, by its official list where the room has it.
    Format(Option<&'a RoomList>),
    /// None.
    None,
    /// This list's.
    List(&'a RoomList),
}

impl super::LobbyGame {
    /// The format this table is played in, by Scryfall's key: a ranked duel's
    /// own, the only one its host admits, or the one every deck here is of.
    /// `None` where nothing says one.
    pub(crate) fn format_played(&self) -> Option<String> {
        if let Some(ranked) = self.ranked {
            return Some(ranked.format_key().to_owned());
        }
        if let [only] = &self.rules.formats[..] {
            return Some(only.format.clone());
        }
        let mut decks = self.seats.iter().filter_map(|seat| seat.deck.as_ref());
        let first = &decks.next()?.format;
        (!first.is_empty() && decks.all(|deck| deck.format == *first)).then(|| first.clone())
    }
}

impl RoomRules {
    /// The rules a room had before it could admit several formats: a list
    /// that must be kept, or a format that is only warned about.
    #[must_use]
    pub fn of_pair(format: Option<String>, list: Option<RoomList>) -> Self {
        let Some(list) = list else {
            return Self {
                formats: format
                    .map(|format| Admitted {
                        format,
                        ..Admitted::default()
                    })
                    .into_iter()
                    .collect(),
                ..Self::default()
            };
        };
        let row = &list.body.row;
        let format = format.unwrap_or_else(|| row.format.clone());
        let official = row.builtin && same_format(&row.format, &format);
        let (bans, official) = if official {
            (Bans::Format, Some(list))
        } else {
            (Bans::List(list), None)
        };
        Self {
            formats: vec![Admitted {
                format,
                bans: None,
                official,
            }],
            bans,
            strict: true,
        }
    }

    /// The one format and the one list every deck must keep to, for whoever
    /// reads only those two. A room they do not describe has none.
    #[must_use]
    pub fn pair(&self) -> (Option<&str>, Option<&RoomList>) {
        let list = |hold| match hold {
            Hold::Format(list) => list,
            Hold::List(list) => Some(list),
            Hold::None => None,
        };
        match &self.formats[..] {
            [] => (None, list(self.table_hold()).filter(|_| self.strict)),
            [one] => (
                Some(one.format.as_str()).filter(|format| *format != FREEFORM),
                list(self.hold_of(one)).filter(|_| self.strict),
            ),
            _ => (None, None),
        }
    }

    /// Whether [`Self::pair`] says all of it.
    #[must_use]
    pub fn is_pair(&self) -> bool {
        let (format, list) = self.pair();
        *self == Self::of_pair(format.map(str::to_owned), list.cloned())
    }

    fn table_hold(&self) -> Hold<'_> {
        match &self.bans {
            Bans::Format => Hold::Format(None),
            Bans::None => Hold::None,
            Bans::List(list) => Hold::List(list),
        }
    }

    fn hold_of<'a>(&'a self, one: &'a Admitted) -> Hold<'a> {
        match one.bans.as_ref().unwrap_or(&self.bans) {
            Bans::Format => Hold::Format(one.official.as_ref()),
            Bans::None => Hold::None,
            Bans::List(list) => Hold::List(list),
        }
    }

    /// Every list the room has a copy of; one may come twice.
    pub fn lists(&self) -> impl Iterator<Item = &RoomList> {
        self.formats
            .iter()
            .flat_map(|one| {
                let held = one.bans.as_ref().and_then(Bans::list);
                held.into_iter().chain(&one.official)
            })
            .chain(self.bans.list())
    }

    /// [`Self::lists`], to be read again.
    pub(crate) fn lists_mut(&mut self) -> impl Iterator<Item = &mut RoomList> {
        self.formats
            .iter_mut()
            .flat_map(|one| {
                let held = one.bans.as_mut().and_then(Bans::list_mut);
                held.into_iter().chain(&mut one.official)
            })
            .chain(self.bans.list_mut())
    }

    /// Whether a deck meets more than advice at this room's doors, or meets a
    /// list that has to be read again first.
    pub(crate) fn guarded(&self) -> bool {
        self.strict || self.lists().next().is_some()
    }

    /// Whether these are `held` with its lists read again: the same choice,
    /// and no list older than the one it had.
    pub(crate) fn follows(&self, held: &Self) -> bool {
        let choice = |rules: &Self| {
            let bans = |bans: &Bans| match bans {
                Bans::Format => (BansFrom::Format, None),
                Bans::None => (BansFrom::None, None),
                Bans::List(list) => (BansFrom::List, Some(list.id)),
            };
            let formats: Vec<_> = rules
                .formats
                .iter()
                .map(|one| {
                    let official = one.official.as_ref().map(|list| list.id);
                    (one.format.clone(), one.bans.as_ref().map(bans), official)
                })
                .collect();
            (formats, bans(&rules.bans), rules.strict)
        };
        choice(self) == choice(held)
            && self
                .lists()
                .zip(held.lists())
                .all(|(now, then)| now.body.row.version >= then.body.row.version)
    }

    /// The list a deck of `format` is held to here, or without one the list
    /// that holds for every deck, else the first there is.
    pub(crate) fn list_for(&self, format: Option<&str>) -> Option<&RoomList> {
        let Some(format) = format else {
            return self.pair().1.or_else(|| self.lists().next());
        };
        let one = self
            .formats
            .iter()
            .find(|one| same_format(&one.format, format));
        match one.map_or_else(|| self.table_hold(), |one| self.hold_of(one)) {
            Hold::Format(list) => list,
            Hold::List(list) => Some(list),
            Hold::None => None,
        }
    }

    /// Which admitted format a deck is held to: the one its player gave it
    /// where that is admitted, else the first whose sizes it has.
    fn admitted(&self, declared: &str, size: DeckSize) -> Option<&Admitted> {
        let formats = self.formats.iter().map(|one| one.format.as_str());
        self.formats.get(admitted(formats, declared, size)?)
    }
}

impl Bans {
    const fn list(&self) -> Option<&RoomList> {
        match self {
            Self::List(list) => Some(list),
            Self::Format | Self::None => None,
        }
    }

    const fn list_mut(&mut self) -> Option<&mut RoomList> {
        match self {
            Self::List(list) => Some(list),
            Self::Format | Self::None => None,
        }
    }
}

/// What decides which format and which bans a deck of a table is held to.
#[derive(Clone, Copy, Debug)]
pub(crate) struct View<'a> {
    rules: &'a RoomRules,
    /// The format of the host's own deck, for a table that goes by it.
    host: Option<&'a str>,
    giant: bool,
    sixty: bool,
}

impl<'a> View<'a> {
    /// The format a deck is held to and its bans. Two-Headed Giant with sixty
    /// life is Commander whatever was chosen, and with thirty no Commander
    /// deck has to be one.
    pub(crate) fn hold(self, declared: &'a str, size: DeckSize) -> (&'a str, Hold<'a>) {
        let admitted = self.rules.admitted(declared, size);
        let named = admitted
            .map(|one| one.format.as_str())
            .or_else(|| self.host.filter(|&format| format != FREEFORM))
            .unwrap_or(declared);
        let format = match (self.giant, self.sixty) {
            (true, true) => "commander",
            (true, false) if named == "commander" => FREEFORM,
            _ => named,
        };
        let hold = admitted.map_or_else(|| self.rules.table_hold(), |one| self.rules.hold_of(one));
        // The format's own bans are those of the format it is held to.
        let hold = match hold {
            Hold::Format(list) => {
                Hold::Format(list.filter(|list| same_format(&list.body.row.format, format)))
            }
            other => other,
        };
        (format, hold)
    }
}

/// [`View`] with everything it reads, to be asked beside the lobby.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Terms {
    pub(crate) rules: RoomRules,
    /// The format of the host's own deck.
    pub(crate) host_format: Option<String>,
    by_host: bool,
    /// Whether it is a Two-Headed Giant table.
    pub(crate) giant: bool,
    /// Whether it starts at sixty life.
    pub(crate) sixty: bool,
}

impl Terms {
    /// The same table under another setup.
    pub(crate) fn set_up(&mut self, setup: &RoomSetup) {
        self.by_host = setup.format.is_host();
        self.giant = setup.two_headed_giant;
        self.sixty = setup.starting_life == 60;
    }

    pub(crate) fn view(&self) -> View<'_> {
        View {
            rules: &self.rules,
            host: self.host_format.as_deref().filter(|_| self.by_host),
            giant: self.giant,
            sixty: self.sixty,
        }
    }
}

impl LobbyGame {
    /// What the host's own deck plays.
    fn host_format(&self) -> Option<&str> {
        self.seats
            .iter()
            .find(|s| s.account_id.is_some() && s.account_id == self.host)?
            .deck
            .as_ref()
            .map(|d| d.format.as_str())
    }

    /// What decides the rules the table's decks are read by, as it stands.
    pub(crate) fn view(&self) -> View<'_> {
        View {
            rules: &self.rules,
            host: self.host_format().filter(|_| self.setup.format.is_host()),
            giant: self.setup.two_headed_giant,
            sixty: self.setup.starting_life == 60,
        }
    }

    /// [`Self::view`], to be taken along.
    pub(crate) fn terms(&self) -> Terms {
        let mut terms = Terms {
            rules: self.rules.clone(),
            host_format: self.host_format().map(str::to_owned),
            by_host: false,
            giant: false,
            sixty: false,
        };
        terms.set_up(&self.setup);
        terms
    }

    /// What the table holds a deck to as `me` may see it.
    pub(crate) fn table_terms(&self, me: &str) -> TableTerms {
        let here = self.hosted_by(me)
            || self
                .seats
                .iter()
                .any(|seat| seat.account_id.as_deref() == Some(me));
        let seen = |list: &RoomList| {
            let row = &list.body.row;
            HeldList {
                id: self.hosted_by(me).then(|| list.id.to_string()),
                builtin: row.builtin,
                name: (here || row.builtin).then(|| row.name.clone()),
                version: here.then_some(row.version),
            }
        };
        let from = |bans: &Bans| match bans {
            Bans::Format => (BansFrom::Format, None),
            Bans::None => (BansFrom::None, None),
            Bans::List(list) => (BansFrom::List, Some(seen(list))),
        };
        let (bans, list) = from(&self.rules.bans);
        TableTerms {
            formats: self
                .rules
                .formats
                .iter()
                .map(|one| {
                    let own = one.bans.as_ref().map(from);
                    let (bans, list) = own.map_or((None, None), |(bans, list)| (Some(bans), list));
                    FormatTerms {
                        format: one.format.clone(),
                        bans,
                        list,
                    }
                })
                .collect(),
            bans,
            list,
            strict: self.rules.strict,
        }
    }
}

/// Which list an answer was given by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ByBans {
    Format(Option<(Uuid, i64)>),
    None,
    List(Uuid, i64),
}

impl Hold<'_> {
    /// What tells this hold from another one.
    pub(super) fn key(self) -> ByBans {
        let of = |list: &RoomList| (list.id, list.body.row.version);
        match self {
            Self::Format(list) => ByBans::Format(list.map(of)),
            Self::None => ByBans::None,
            Self::List(list) => {
                let (id, version) = of(list);
                ByBans::List(id, version)
            }
        }
    }

    /// Whether what this says of a card is its host's alone to know.
    pub(super) fn private(self) -> bool {
        matches!(self, Self::List(list) if !list.body.row.builtin)
    }

    /// What a refusal calls the bans: a list's name, an official one's key.
    pub(crate) fn name(self, format: &str) -> String {
        match self {
            Self::Format(Some(list)) | Self::List(list) => list.body.row.name.clone(),
            Self::Format(None) | Self::None => format.to_owned(),
        }
    }
}

#[cfg(test)]
mod tests;
