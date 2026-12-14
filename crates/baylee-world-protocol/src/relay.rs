//! Private links. Only the gateway authenticates owners and assigns connections.
use crate::{ChatChannel, Command, Event, NpcPosition, Point, Position, Zone};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Result from the game host, never from a player or zone.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Outcome {
    /// Team win.
    Victory,
    /// Team loss.
    Defeat,
    /// Rules draw.
    Draw,
    /// Technical closure without an outcome.
    Aborted,
    /// Pending game.
    Active,
}

/// Public encounter presentation, frozen when the realm accepts a challenge.
/// Only one inhabitant is challenged, even if a party faces multiple seats.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rival {
    /// Arena of the actual encounter, independent of difficulty.
    pub zone: Zone,
    /// Both authored translations for every participant.
    pub name: crate::Words,
}

impl Rival {
    /// Name the first seat as the NPC and distinguish the remaining copies.
    #[must_use]
    pub fn label(&self, german: bool, offset: usize) -> String {
        let name = if german { &self.name.de } else { &self.name.en };
        match offset {
            1 => format!("{name} II"),
            2 => format!("{name} III"),
            3 => format!("{name} IV"),
            _ => name.clone(),
        }
    }
}

/// Frozen gameplay inputs for a single seated participant.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entrant {
    /// Gateway link, distinct from the participant's visible identity.
    pub session: Uuid,
    /// Index into the starter set.
    pub starter: u8,
    /// Life granted by equipped gear.
    pub bonus_life: u8,
    /// Starter-specific additional card.
    pub earned: bool,
    /// Confirmed wins determine which extra copies are available.
    #[serde(default)]
    pub victories: u32,
    /// Tradable copies frozen with the rest of the loadout.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cards: Vec<u8>,
    /// Frozen card counts of the active slot. Empty selects its starter.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub deck: Vec<u8>,
}

/// Inputs to the realm from the trusted relay.
#[derive(Serialize, Deserialize)]
pub enum GatewayIn {
    /// Authenticated arrival.
    Join {
        /// New connection.
        session: Uuid,
        /// Stable pseudonym for persistence.
        owner: String,
        /// Public name.
        name: String,
    },
    /// Authenticated command.
    Input {
        /// Current link.
        session: Uuid,
        /// Player intent.
        command: Command,
    },
    /// Resolve a live audience. The text and block lists stay at the gateway.
    Chat {
        /// Authenticated sender's link.
        session: Uuid,
        /// One-use key to the pending message.
        request: Uuid,
        /// Audience to resolve.
        channel: ChatChannel,
    },
    /// Player disconnected.
    Leave {
        /// Closing link.
        session: Uuid,
    },
    /// Zone simulation frame.
    Worker {
        /// Worker link ID.
        worker: Uuid,
        /// Worker request.
        message: WorkerUp,
    },
    /// Lost a worker.
    Lost {
        /// Closed worker ID.
        worker: Uuid,
    },
    /// Confirmed host result or status.
    Outcome {
        /// Reservation key.
        encounter: Uuid,
        /// Team result.
        result: Outcome,
    },
}

/// Private realm responses. May contain credentials via an event.
#[derive(Serialize, Deserialize)]
pub enum RealmOut {
    /// The sender's current audience, including their own echo.
    Chat {
        /// Sending link.
        session: Uuid,
        /// Exact gateway request.
        request: Uuid,
        /// Sender's public avatar ID.
        author: Uuid,
        /// Live links in the current zone or party.
        recipients: Vec<Uuid>,
    },
    /// Single-recipient message.
    Player {
        /// Exact destination.
        session: Uuid,
        /// Client projection.
        event: Event,
    },
    /// Close a stale connection.
    Disconnect {
        /// Revoked session.
        session: Uuid,
    },
    /// Simulation order.
    Worker {
        /// Worker link ID.
        worker: Uuid,
        /// Command.
        message: WorkerDown,
    },
    /// Reserve an engine for this party.
    Launch {
        /// Durable correlation ID.
        encounter: Uuid,
        /// One to four human seats.
        players: Vec<Entrant>,
        /// Scenario difficulty picked from the server content pack.
        tier: u8,
        /// Public name and region from the same world reservation.
        rival: Rival,
    },
    /// Query the authenticated result after interruption.
    Reconcile {
        /// Existing reservation.
        encounter: Uuid,
    },
    /// Publish or withdraw access to the realm.
    Ready(bool),
}

/// Zone reports. A worker has no write access to progress or possessions.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum WorkerUp {
    /// Capacity and content fingerprint.
    Hello {
        /// Concurrent zones.
        capacity: u8,
        /// Exact agreed content digest.
        content: String,
    },
    /// Simulation update.
    Frame {
        /// Assigned region.
        zone: Zone,
        /// Monotonic fencing value within this realm connection.
        epoch: u64,
        /// Changed characters.
        actors: Vec<Position>,
        /// Changed inhabitants.
        npcs: Vec<NpcPosition>,
    },
    /// Liveness probe.
    Heartbeat,
}

/// Temporary orders superseding one NPC's patrol for the current lease.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum NpcOrder {
    /// Pause a speaker at their current location.
    Hold(u16),
    /// Follow the public character until the realm releases the target.
    Pursue {
        /// Local enemy identifier.
        enemy: u16,
        /// Public character identifier, never an account or session.
        target: Uuid,
    },
}

/// Zone control channel. The worker starts with an empty roster on assignment.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum WorkerDown {
    /// Replace all temporary NPC orders in this assignment. Omitted
    /// inhabitants resume their own route.
    Orders {
        /// Region key.
        zone: Zone,
        /// Assignment generation.
        epoch: u64,
        /// At most one order per local NPC.
        orders: Vec<NpcOrder>,
    },
    /// Start a region.
    Assign {
        /// Region key.
        zone: Zone,
        /// Assignment generation.
        epoch: u64,
    },
    /// Stop a region.
    Revoke {
        /// Region key.
        zone: Zone,
        /// Assignment generation.
        epoch: u64,
    },
    /// Restore a player.
    Enter {
        /// Region key.
        zone: Zone,
        /// Assignment generation.
        epoch: u64,
        /// Public player ID.
        id: Uuid,
        /// Safe position.
        at: Point,
    },
    /// Remove a player.
    Leave {
        /// Region key.
        zone: Zone,
        /// Assignment generation.
        epoch: u64,
        /// Public player ID.
        id: Uuid,
    },
    /// Player destination.
    Move {
        /// Region key.
        zone: Zone,
        /// Assignment generation.
        epoch: u64,
        /// Public player ID.
        id: Uuid,
        /// Requested destination.
        to: Point,
    },
    /// Renew the link.
    Heartbeat,
    /// Direct the traveller for a few ticks or stop them at the worker.
    Steer {
        /// Region key.
        zone: Zone,
        /// Assignment generation.
        epoch: u64,
        /// Public player ID.
        id: Uuid,
        /// A heading scaled to 100 or zero to stop.
        direction: Point,
    },
}
