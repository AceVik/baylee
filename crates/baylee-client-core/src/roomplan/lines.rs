//! The changes a proposal is made of, as lines a host reads: what each would
//! change in this room, whether it can, and why not.

use crate::assistant::TableLoops;
use crate::assistant::steps::{Cannot, GameKind};
use crate::i18n::Lang;
use baylee_cards::formats::{FREEFORM, same_format};
use std::collections::BTreeMap;

/// A deck the host may give.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Offered {
    /// Its id.
    pub id: String,
    /// Its name.
    pub name: String,
    /// Whether it is one of the host's own.
    pub own: bool,
    /// Its format's key.
    pub format: String,
    /// Whether it breaks its format's rules. A table of one format gives an
    /// AI no such deck.
    pub illegal: bool,
    /// Whether it holds a card this server does not play, so that nobody can
    /// take it.
    pub blocked: bool,
}

impl Offered {
    /// Whether whoever has the chair may be given it, at a table that takes
    /// decks of `formats` alone, or of any where it names none. The host's own
    /// chair takes a deck of any format, as it does in the picker.
    pub(super) fn fits(&self, own_chair: bool, formats: &[String]) -> bool {
        !self.blocked
            && if own_chair {
                self.own
            } else {
                formats.is_empty()
                    || !self.illegal && formats.iter().any(|format| self.is_of(format))
            }
    }

    fn is_of(&self, format: &str) -> bool {
        format == FREEFORM || same_format(format, &self.format)
    }
}

/// A ban list the host may choose.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BanList {
    /// Its id.
    pub id: String,
    /// Its name as the host reads it.
    pub name: String,
    /// How a listing says which one a table has.
    pub listed: Listed,
}

/// The ban list of a table in a listing: whether it is an official one, and
/// its name there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Listed {
    /// Whether it is an official one, which goes by its format's key.
    pub builtin: bool,
    /// The name, where the listing gives one.
    pub name: String,
}

/// What this client knows beside the room.
#[derive(Clone, Debug, Default)]
pub struct Facts {
    /// The language the host reads.
    pub lang: Lang,
    /// The host's decks and the server's.
    pub decks: Vec<Offered>,
    /// The ban lists.
    pub lists: Vec<BanList>,
    /// The gateway's models that can be asked for now, by id and name.
    pub models: Vec<(String, String)>,
    /// Card names of an answer as this client's cards spell them.
    pub cards: BTreeMap<String, String>,
    /// How many decks an AI's chair may be given, one of them drawn at the
    /// start. An older server takes one, and only one of the host's own.
    pub most: usize,
    /// What the client's own choice among decks starts from.
    pub seed: u64,
}

/// Under what a line stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Group {
    /// A player leaves by the host's word. It stands by itself, before
    /// everything else.
    Leaves,
    /// Seats and teams.
    Seats,
    /// AIs and decks.
    Players,
    /// The room's rules and what chairs start with.
    Rules,
    /// Name, invitation and start.
    Room,
    /// The room goes to somebody else. It stands by itself.
    Host,
}

/// One change.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum What {
    /// Who sits where: who has each seat afterwards.
    Seats(Vec<u8>),
    /// The teams by turns around the table.
    Spread,
    /// Somebody's team, 0 for none.
    Team {
        /// Who.
        who: u8,
        /// The team.
        team: u8,
    },
    /// Hold somebody to their seat, or let them go.
    Fix {
        /// Who.
        who: u8,
        /// Hold or let go.
        fixed: bool,
    },
    /// How many chairs.
    Chairs(u8),
    /// What is played.
    Game(GameKind),
    /// Starting life.
    Life(u16),
    /// Free mulligans.
    Mulligans(u8),
    /// Endless loops.
    Loops(TableLoops),
    /// What somebody starts with beside the rules.
    Start {
        /// Who.
        who: u8,
        /// Their own life.
        life: Option<u16>,
        /// Permanents, one entry a copy.
        cards: Vec<String>,
        /// Whether one of the cards is none this client knows. What the
        /// answer called it is not kept: it is no name of anything.
        unknown: bool,
    },
    /// They start as the rules say.
    ClearStart {
        /// Who.
        who: u8,
    },
    /// They start as another does.
    CopyStart {
        /// Who.
        who: u8,
        /// The other.
        from: u8,
    },
    /// The room's name.
    Name(String),
    /// A team's name; none for its number.
    TeamName {
        /// Which.
        team: u8,
        /// It.
        name: Option<String>,
    },
    /// The ban list, or none.
    BanList(Option<BanList>),
    /// The house AI, at a level where one is named.
    House {
        /// Where: who has the chair now.
        who: u8,
        /// The level's key.
        level: Option<&'static str>,
    },
    /// A model of the gateway's by id and name.
    Model {
        /// Where: who has the chair now.
        who: u8,
        /// Which, where one can be told.
        model: Option<(String, String)>,
    },
    /// The host removes a player.
    Remove {
        /// Who.
        who: u8,
        /// Their whole name when the words were said. Nobody else is meant,
        /// whoever has the chair by then.
        player: String,
    },
    /// An AI leaves.
    Open {
        /// Which.
        who: u8,
    },
    /// Somebody's decks by id and name; none is what an AI plays by itself.
    Decks {
        /// Whose.
        who: u8,
        /// Them.
        decks: Vec<(String, String)>,
    },
    /// Another host.
    Host {
        /// Who.
        who: u8,
    },
    /// Copy the invitation.
    Invite,
    /// The host's own readiness.
    Ready(bool),
    /// Start the game.
    Begin,
    /// What the words asked for and no step can do.
    Cannot(Cannot),
}

/// Why a line cannot be done in this room.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reason {
    /// The room has no such control ([`Cannot`]).
    Asked(Cannot),
    /// There is no such seat.
    NoSeat,
    /// The seat changed hands since the words were said.
    Gone,
    /// A person sits there.
    Taken,
    /// Nobody sits there.
    NobodyThere,
    /// A model stays on its seat.
    ModelStays,
    /// This room does not move people.
    NoMoves,
    /// There are no two teams.
    NoTeams,
    /// A person would lose their chair.
    PersonStays,
    /// Two-Headed Giant has four seats.
    GiantSeats,
    /// Two-Headed Giant starts at 30 or 60 life, the same for everybody.
    GiantLife,
    /// A card this client does not know.
    UnknownCard,
    /// More permanents than a chair starts with.
    TooManyCards,
    /// No deck that fits.
    NoDeck,
    /// This deck does not fit the room.
    DeckRefused(String),
    /// The host's own chair takes one deck.
    OneDeck,
    /// More decks than an AI's chair takes here.
    TooManyDecks,
    /// The server is older than this question.
    OldServer,
    /// Several models are offered and none was named.
    WhichModel,
    /// No model is offered.
    NoModel,
    /// Not a name a room or team can have.
    BadName,
    /// No team of this number.
    NoTeam,
    /// Only a person can have the room.
    NotAPerson,
    /// Only a room on a server has this.
    Local,
    /// Somebody still has to say they are ready.
    NotReady,
    /// The host is ready with a deck, and nothing starts without them.
    HostStarts,
    /// A seat is still free.
    FreeSeats,
    /// Everybody would be on one side.
    OneSide,
    /// The room gives no way there.
    NoWay,
}

/// How a line stands in the room as it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum State {
    /// It can be done.
    Can,
    /// It is so already.
    Already,
    /// It cannot be done.
    No(Reason),
}

/// One line of the proposal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    /// What it changes.
    pub what: What,
    /// Whether the host wants it.
    pub on: bool,
    /// How it stands.
    pub state: State,
    /// Whether that is news: the room changed since the host last looked.
    pub news: bool,
    /// Which step of the answer it is of.
    pub(super) step: usize,
}

impl What {
    /// Whether a room has only one of this, so that a second one takes the
    /// place of the first.
    pub(super) const fn once(&self) -> bool {
        matches!(
            self,
            Self::Seats(_)
                | Self::Chairs(_)
                | Self::Game(_)
                | Self::Life(_)
                | Self::Mulligans(_)
                | Self::Loops(_)
                | Self::Name(_)
                | Self::BanList(_)
                | Self::Host { .. }
                | Self::Ready(_)
        )
    }
}

impl Line {
    /// Whether it will be done on Accept.
    #[must_use]
    pub fn counts(&self) -> bool {
        self.on && self.state == State::Can
    }

    /// Under what it stands.
    #[must_use]
    pub const fn group(&self) -> Group {
        match self.what {
            What::Seats(_)
            | What::Spread
            | What::Team { .. }
            | What::Fix { .. }
            | What::Chairs(_)
            | What::TeamName { .. } => Group::Seats,
            What::House { .. } | What::Model { .. } | What::Open { .. } | What::Decks { .. } => {
                Group::Players
            }
            What::Game(_)
            | What::Life(_)
            | What::Mulligans(_)
            | What::Loops(_)
            | What::Start { .. }
            | What::ClearStart { .. }
            | What::CopyStart { .. }
            | What::BanList(_) => Group::Rules,
            What::Host { .. } => Group::Host,
            What::Remove { .. } => Group::Leaves,
            What::Name(_) | What::Invite | What::Ready(_) | What::Begin | What::Cannot(_) => {
                Group::Room
            }
        }
    }

    /// Whether the host should look twice: no press takes it back.
    #[must_use]
    pub const fn for_good(&self) -> bool {
        matches!(
            self.what,
            What::Host { .. } | What::Remove { .. } | What::Begin | What::Model { .. }
        )
    }
}
