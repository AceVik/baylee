//! A ranked seat on its way: the host that is asked, what it wants agreed to,
//! and the seat itself.
use crate::{
    Endpoint, Error,
    ranked::{
        Assignment, Format, Id, QueueState,
        replica::{self, Fence, HostConsentOffer, TableDeck},
    },
    terms::TermsDocument,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Pending gateway-local admission. No credential can be formatted or
/// forwarded to a caller-supplied destination.
pub struct RankedHost {
    pub(crate) endpoint: Endpoint,
    pub(crate) claim: Claim,
    pub(crate) assignment: Assignment,
    pub(crate) fence: Fence,
    pub(crate) bearer: replica::relay::Secret,
    pub(crate) consent: Option<RankedConsent>,
    pub(crate) renew_at: web_time::Instant,
}

/// Whose seat a relay call is for, and so where Central's assignment for it
/// is read: a person's queue entry (`Status`), or an AI account's match
/// among its live ones (`Ai::Work`, baylee-central `docs/ai-players.md` §4),
/// which no ticket holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Claim {
    /// The account's queue entry.
    Ticket(Id),
    /// An AI account's match, by its id.
    Match(Id),
}

/// A specific unclaimed ranked seat's published gateway terms. The document
/// and destination come from Central and acceptance uses the same account.
#[derive(Clone)]
pub struct RankedConsent {
    pub(crate) key: Id,
    pub(crate) assignment: Assignment,
    pub(crate) document: TermsDocument,
}

crate::clerk::wire::choice!(Claim as ClaimWire { Ticket(key: Id), Match(id: Id) });

crate::clerk::wire::record!(RankedConsent {
    key: Id,
    assignment: Assignment,
    document: TermsDocument,
});

crate::clerk::wire::record!(RankedHost {
    endpoint: Endpoint,
    claim: Claim,
    assignment: Assignment,
    fence: Fence,
    bearer: replica::relay::Secret,
    consent: Option<RankedConsent>,
    renew_at: web_time::Instant,
});

impl RankedHost {
    /// This host requires a decision before the frozen deck may be submitted.
    #[must_use]
    pub fn consent(&self) -> Option<&RankedConsent> {
        self.consent.as_ref()
    }
}

impl RankedConsent {
    /// Central-verified translations and digest of the document shown.
    #[must_use]
    pub fn document(&self) -> &TermsDocument {
        &self.document
    }

    /// The verified match host whose terms would be accepted.
    #[must_use]
    pub fn origin(&self) -> &str {
        &self.assignment.origin
    }

    /// Whether the same authenticated queue entry still needs this decision.
    #[must_use]
    pub fn matches(&self, state: &QueueState) -> bool {
        matches!(state, QueueState::Assigned{key, assignment} if *key == self.key && same_match(assignment, &self.assignment))
    }
}

/// A seated 1v1 whose gateway response was confirmed by a second Central read.
pub struct RankedPlay {
    /// Trusted Central origin of the socket relay.
    pub relay_origin: String,
    /// Leadership observed while acquiring the one-use ticket.
    pub fence: Fence,
    /// Fresh Central assignment for the exact account and deck.
    pub assignment: Assignment,
    /// Private game seat at that gateway.
    pub seat: RankedSeat,
    /// Monotonic instant to refresh the host's live session during a long duel.
    pub renew_at: web_time::Instant,
}

pub(crate) fn same_match(left: &Assignment, right: &Assignment) -> bool {
    left.account == right.account
        && left.match_id == right.match_id
        && left.host_id == right.host_id
        && left.origin == right.origin
        && left.format == right.format
        && left.seat == right.seat
        && left.deck == right.deck
}

/// The operator named by Central and the exact, digest-checked text to show.
#[derive(Clone, PartialEq, Eq)]
pub struct RankedHostDocument {
    /// Current host identity, function and the account's standing.
    pub offer: HostConsentOffer,
    /// Full verified terms, including translations, if this operator publishes any.
    pub document: Option<TermsDocument>,
}

/// A participant's view of all operators who may receive match data. Bound to
/// the Central account, match, generation and each exact document version.
#[derive(Clone)]
pub struct RankedHostDocuments {
    /// Assigned hosting generation.
    pub fence: Fence,
    /// All named operators whom the UI must display.
    pub hosts: Vec<RankedHostDocument>,
    pub(crate) owner: Id,
    pub(crate) endpoint: Endpoint,
}

crate::clerk::wire::record!(RankedHostDocuments {
    fence: Fence,
    hosts: Vec<RankedHostDocument>,
    owner: Id,
    endpoint: Endpoint,
});

/// Why no ranked seat was taken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SeatRefusal {
    /// The match's own host does not take the decks: no match will come of
    /// it. The relay hands on that it refused and not why
    /// ([`Account::check_ranked_deck`] asks for the reason).
    Deck,
    /// Everything else.
    Error(Error),
}

impl From<Error> for SeatRefusal {
    fn from(error: Error) -> Self {
        Self::Error(error)
    }
}

impl From<SeatRefusal> for Error {
    fn from(refusal: SeatRefusal) -> Self {
        match refusal {
            SeatRefusal::Deck => Self::Rejected,
            SeatRefusal::Error(error) => error,
        }
    }
}

/// What Central showed of a match's two decks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableDecks {
    /// The format Central holds the match in.
    pub format: Format,
    /// Both chairs in seat order. The other chair's details are missing
    /// until the game has started.
    pub decks: [TableDeck; 2],
    /// Central has taken this chair's title, or refused it for this match:
    /// it is not sent again.
    pub title_settled: bool,
}

/// Immutable source-deck rows, including the zones actually played. Private to
/// the player and the gateway assigned to run the game.
#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RankedDeck {
    /// Independent ranked queue.
    pub format: Format,
    /// Main-deck lines in the normal deck export notation.
    pub cards: Vec<String>,
    /// Registered sideboard, kept separate for the game.
    pub sideboard: Vec<String>,
    /// Command-zone names, in their printed order.
    pub commanders: Vec<String>,
}

/// A gateway-local ranked seat capability. Intentionally has no Debug implementation.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RankedSeat {
    /// The engine game selected by Central.
    pub game_id: Uuid,
    /// The account's assigned seat in this duel.
    pub seat: u32,
    /// Transport credential, wiped on drop.
    #[serde(deserialize_with = "super::gateway::seat_secret")]
    pub seat_token: zeroize::Zeroizing<String>,
}

impl RankedSeat {}
