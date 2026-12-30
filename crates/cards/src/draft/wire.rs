//! Records shared by online and local drafts. No request chooses a seat.

use super::DraftSource;
use baylee_core::ids::CardIndex;
use serde::{Deserialize, Serialize};

/// Open drafts and the caller's own table.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DraftLobby {
    /// Tables still accepting players.
    pub rooms: Vec<DraftRoom>,
    /// Present only for a seated player.
    pub current: Option<DraftTable>,
    /// Whether this host takes the password of a [`DraftRequest`] and invites
    /// to drafts. A host from before it does not say.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub doors: bool,
}

/// Public room listing, without a deal seed or the host's cube rows.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DraftRoom {
    /// Opaque room identifier.
    pub id: String,
    /// Public table name.
    pub name: String,
    /// Total number of chairs including those the house will take.
    pub seats: usize,
    /// Display names in seating order.
    pub players: Vec<String>,
    /// What the table opens. Absent from a gateway without the list of
    /// sets.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub product: Option<DraftProduct>,
    /// Whether joining needs a password or an invitation. Never the password.
    #[serde(default)]
    pub locked: bool,
}

/// What a table opens, for whoever might join it. A cube names nothing.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DraftProduct {
    /// How the packs are made.
    pub kind: ProductKind,
    /// The set or edition code, if one was chosen.
    #[serde(default)]
    pub set: Option<String>,
    /// Its English name.
    #[serde(default)]
    pub name: Option<String>,
}

/// The kinds of [`DraftSource`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ProductKind {
    /// Baylee packs of a set, or of every card without one.
    Baylee,
    /// The boosters a set was sold in.
    Booster,
    /// The eight-card editions of 1994.
    Edition,
    /// A cube.
    Cube,
    /// Six boosters straight to deck building.
    Sealed,
    /// A different set in each of three rounds.
    Chaos,
    /// A kind this build does not know.
    #[serde(other)]
    Other,
}

/// The round robin so far. Answered by `GET /lobby/draft/{id}/standings` to
/// the players of that draft; an older gateway has no such route.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DraftStandings {
    /// Every chair, best first: matches won, then fewer lost, then drawn. Who
    /// has not played stands below everybody who has. Among equals the row's
    /// order means nothing: they share a [`place`](DraftStanding::place).
    pub rows: Vec<DraftStanding>,
}

/// One chair in the standings. A match is a single game.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DraftStanding {
    /// Zero-based chair, as in [`DraftRoom::players`].
    pub seat: usize,
    /// From 1. Equal results share a place, and the next one is left out:
    /// 1, 2, 2, 4.
    pub place: u8,
    /// Matches won.
    pub wins: u8,
    /// Matches lost.
    pub losses: u8,
    /// Matches nobody won.
    pub draws: u8,
    /// This chair's match in every round, the first round first. A table has
    /// an even number of chairs, so nobody ever has a bye.
    pub matches: Vec<DraftMatch>,
}

/// One chair's match of one round.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DraftMatch {
    /// The chair opposite.
    pub opponent: usize,
    /// How it stands.
    pub result: MatchResult,
    /// This chair lost because its player was away from the match for ten
    /// minutes.
    #[serde(default)]
    pub away: bool,
}

/// How a match stands for one of its chairs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MatchResult {
    /// Its round has not come, or nobody has started it.
    Open,
    /// It is being played.
    Running,
    /// This chair won.
    Won,
    /// The other chair won.
    Lost,
    /// Nobody won, or the game ended without a result.
    Drawn,
    /// The round went on without it: two house players, or nobody came.
    Skipped,
    /// A state this build does not know.
    #[serde(other)]
    Other,
}

/// One player's draft through deck registration and match play.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DraftTable {
    /// This player's room.
    pub room: DraftRoom,
    /// Whether this player can start the draft.
    pub host: bool,
    /// Private projection after the packs have been dealt.
    pub view: Option<DraftView>,
    /// This player's assigned game, if any.
    pub game_id: Option<String>,
    /// Time until the house answers outstanding decisions.
    pub seconds_left: Option<u64>,
    /// Match round, separate from the booster number.
    pub round: usize,
    /// Number of match rounds.
    pub rounds: usize,
    /// Zero-based chair paired with the caller for this match.
    pub opponent: Option<usize>,
    /// Whether this chair is waiting for other matches to finish.
    pub waiting: bool,
    /// Whether the competition is over.
    pub done: bool,
}

/// A room command. Every command following creation names the room so a
/// delayed message from a previous draft cannot answer in the next one.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum DraftRequest {
    /// Host a new table.
    Create {
        /// Public table name.
        name: String,
        /// Two through eight chairs. Passing packs needs an even count.
        seats: usize,
        /// Which cards to deal.
        source: DraftSource,
        /// Empty leaves the table open. A gateway from before this field
        /// refuses a command that has one, so it never opens a table its
        /// host wanted locked.
        #[serde(default, skip_serializing_if = "String::is_empty")]
        password: String,
    },
    /// Take a chair.
    Join {
        /// Room to join.
        id: String,
        /// For a locked table.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        password: Option<String>,
        /// An invitation of this player to this table, by its identifier. It
        /// stands in for the password and is spent by joining.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        invite: Option<String>,
    },
    /// Deal, filling empty chairs with bots.
    Start {
        /// Room to start.
        id: String,
    },
    /// Give up the chair.
    Leave {
        /// Room to leave.
        id: String,
    },
    /// Answer a pick or register a deck.
    Act {
        /// Room asking.
        id: String,
        /// The seated player's decision.
        action: DraftAction,
    },
    /// Start a paired game.
    Play {
        /// Room that owns the decks.
        id: String,
        /// Match round from the latest table view.
        round: usize,
    },
}

/// What the pod is waiting for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DraftPhase {
    /// Pick one card and pass the rest.
    Picking,
    /// Register main decks.
    Building,
    /// Every deck is frozen.
    Complete,
}

/// One chair's private view. The only other-chair information here is
/// whether that chair has answered.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DraftView {
    /// Zero-based chair in passing order.
    pub seat: usize,
    /// Total chairs in this pod.
    pub seats: usize,
    /// One-based booster number.
    pub round: u8,
    /// Total boosters per chair.
    pub rounds: u8,
    /// One-based pick in this booster.
    pub pick: u8,
    /// Current step.
    pub phase: DraftPhase,
    /// Per chair, whether the current pick or deck is locked in.
    pub ready: Vec<bool>,
    /// This chair's open pack. Empty while waiting after a pick.
    pub pack: Vec<CardIndex>,
    /// This chair's drafted copies in pick order.
    pub pool: Vec<CardIndex>,
    /// Suggested main deck during construction, then the registered list.
    pub main: Vec<CardIndex>,
    /// Land station in white, blue, black, red, green order.
    pub basics: [CardIndex; 5],
}

/// An answer from a human seat.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum DraftAction {
    /// Take a single copy from the pack shown for this pick.
    Pick {
        /// Booster number from the view.
        round: u8,
        /// Pick number from the view.
        pick: u8,
        /// Zero-based position in the offered pack.
        index: usize,
    },
    /// Register a deck. Unused drafted copies become the sideboard.
    Submit {
        /// One index for each main deck copy.
        main: Vec<CardIndex>,
    },
    /// Register the suggested main deck unchanged.
    AutoBuild,
}
