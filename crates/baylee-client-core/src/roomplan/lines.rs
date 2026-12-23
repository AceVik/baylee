//! The changes a proposal is made of, as lines a host reads: what each would
//! change in this room, whether it can, and why not.

use crate::assistant::TableLoops;
use crate::assistant::steps::{Cannot, GameKind};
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
    /// Whether an AI may play it here: at the table as it is, and at one
    /// that takes every format.
    pub fits: [bool; 2],
}

/// What this client knows beside the room.
#[derive(Clone, Debug, Default)]
pub struct Facts {
    /// The host's decks and the server's.
    pub decks: Vec<Offered>,
    /// The ban lists by id and by the name a listing gives them.
    pub lists: Vec<(String, String)>,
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
    /// Seats and teams.
    Seats,
    /// AIs and decks.
    Players,
    /// The room's rules and what chairs start with.
    Rules,
    /// Name, ban list, invitation, host and start.
    Room,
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
        /// A name this client knows no card for.
        unknown: Option<String>,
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
    /// The ban list by id and name, or none.
    BanList(Option<(String, String)>),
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
    /// No card of this name.
    UnknownCard(String),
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
            What::Name(_)
            | What::Host { .. }
            | What::Invite
            | What::Ready(_)
            | What::Begin
            | What::Cannot(_) => Group::Room,
        }
    }

    /// Whether the host should look twice: no press takes it back.
    #[must_use]
    pub const fn for_good(&self) -> bool {
        matches!(
            self.what,
            What::Host { .. } | What::Begin | What::Model { .. }
        )
    }
}
