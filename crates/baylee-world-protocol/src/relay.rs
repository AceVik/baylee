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
/// Each participant sees their opponent, even if a party faces several copies.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rival {
    /// Arena of the actual encounter, independent of difficulty.
    pub zone: Zone,
    /// Two NPC translations or the same public character name in both languages.
    pub name: crate::Words,
}

impl Rival {
    /// A player name is never localized. A full twenty letters may need
    /// more than the 64 UTF-8 bytes reserved for an authored NPC name.
    #[must_use]
    pub fn is_character_name(&self) -> bool {
        self.name.de == self.name.en && crate::valid_name(&self.name.en)
    }

    /// Keep the opponent's name and distinguish additional NPC copies.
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

/// Fully resolved effects from one saved Adventure deck. Only the realm
/// emits these. Card selections use stable Adventure catalogue offsets.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[allow(clippy::struct_excessive_bools)] // Independent, combinable unlocks.
pub struct Opening {
    /// One more card on the initial deal and every redraw.
    pub extra_card: bool,
    /// Raise the cleanup hand limit by one.
    pub extra_hand: bool,
    /// One more free redraw than the table normally grants.
    pub free_mulligan: bool,
    /// Private library look after keeping.
    pub scry: u8,
    /// Start with a white 1/1 Soldier token.
    pub companion: bool,
    /// Start with a tapped Treasure.
    pub treasure: bool,
    /// Start with a Food token.
    pub food: bool,
    /// Guarantee an existing deck copy in each dealt opening hand.
    pub signature: Option<u8>,
    /// Move an existing deck copy to the battlefield before shuffling.
    pub permanent: Option<u8>,
}

impl Opening {
    /// Allowlisted early plays from each of the three starter pools.
    pub const SIGNATURES: [u8; 9] = [2, 3, 6, 14, 18, 19, 26, 32, 33];
    /// Small creatures without choices or triggered abilities on entry.
    pub const PERMANENTS: [u8; 4] = [2, 3, 14, 26];

    /// Structural checks common to progression and table creation. The
    /// gateway also resolves every selected card against the frozen deck.
    #[must_use]
    pub fn valid(&self) -> bool {
        self.scry <= 3
            && !(self.signature.is_some() && self.permanent.is_some())
            && self.signature.is_none_or(|i| Self::SIGNATURES.contains(&i))
            && self.permanent.is_none_or(|i| Self::PERMANENTS.contains(&i))
    }
}

/// One optional challenge modifier. No card name or executable text is
/// accepted from a content pack.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum BossOpening {
    /// Begin with a 1/1 Soldier.
    Vanguard,
    /// Begin with a Food token.
    Supplies,
    /// Begin with a tapped Treasure.
    Treasure,
    /// Scry two after keeping.
    Insight,
    /// One extra opening card.
    Wisdom,
    /// One extra free mulligan.
    Fortune,
}

/// Public, authored adjustments for the house side of an encounter.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EnemySetup {
    /// Overrides the difficulty tier's starting life.
    pub life: Option<u8>,
    /// Applies to each enemy seat.
    pub opening: Option<BossOpening>,
}

impl EnemySetup {
    /// Same ceiling for content validation, previews and table admission.
    #[must_use]
    pub fn valid(self) -> bool {
        self.life.is_none_or(|n| (1..=30).contains(&n))
    }

    /// Resolve the challenge using the same opening effects as player seats.
    #[must_use]
    pub fn effects(self) -> Opening {
        let mut effects = Opening::default();
        match self.opening {
            Some(BossOpening::Vanguard) => effects.companion = true,
            Some(BossOpening::Supplies) => effects.food = true,
            Some(BossOpening::Treasure) => effects.treasure = true,
            Some(BossOpening::Insight) => effects.scry = 2,
            Some(BossOpening::Wisdom) => effects.extra_card = true,
            Some(BossOpening::Fortune) => effects.free_mulligan = true,
            None => (),
        }
        effects
    }
}

/// Frozen gameplay inputs for a single seated participant.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entrant {
    /// The realm derives these limits from the reserved build.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expedition: Option<crate::decks::expedition::Permit>,
    /// Gateway link, distinct from the participant's visible identity.
    pub session: Uuid,
    /// Index into the starter set.
    pub starter: u8,
    /// Current world life at reservation. Gear is already included.
    pub life: u8,
    /// Starting effects for this exact deck slot.
    pub opening: Opening,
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
        /// First team's result. In a practice duel this is the challenger.
        result: Outcome,
        /// First team's engine-confirmed life in the exact launch order, with
        /// zero for eliminated players. Absent for active or aborted games
        /// and for records completed before world protocol version 10.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        final_life: Vec<i32>,
        /// Engine-confirmed elimination flags in the same order as final life.
        /// Absent for active, aborted or pre-migration results.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        eliminated: Vec<bool>,
    },
}

/// An additional authored opponent with its own difficulty and modifiers.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reinforcement {
    /// Public identity.
    pub rival: Rival,
    /// Authored deck and AI difficulty.
    pub tier: u8,
    /// Opening effects and starting life.
    pub enemy: EnemySetup,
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
        /// Extra opponents, one per additional house seat.
        reinforcements: Vec<Reinforcement>,
        /// Same authored challenge modifiers that the player inspected.
        enemy: EnemySetup,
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
    /// Two consenting human seats in a practice duel. Seat zero challenged
    /// seat one. Settlement always uses seat zero's side as the reference.
    Duel {
        /// Durable correlation ID, shared with the character reservation.
        encounter: Uuid,
        /// Frozen loadouts in seat order.
        players: Box<[Entrant; 2]>,
        /// Public character labels in seat order. Each ticket gets its opponent.
        rivals: [Rival; 2],
    },
    /// The coordinator verified visibility against an active reservation.
    Watch {
        /// Authorized viewer's live link.
        session: Uuid,
        /// Internal reservation, never supplied by a player.
        encounter: Uuid,
    },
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
    /// Marks the boundary between frames at the old and new walking speed.
    WalkSpeedApplied {
        /// Assigned region.
        zone: Zone,
        /// Assignment generation.
        epoch: u64,
        /// Public player ID.
        id: Uuid,
        /// Correlation value from the speed order.
        revision: u64,
    },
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
        /// Percentage increase in walking speed.
        speed_percent: u8,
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
    /// Change an admitted player's speed without interrupting their route.
    WalkSpeed {
        /// Region key.
        zone: Zone,
        /// Assignment generation.
        epoch: u64,
        /// Public player ID.
        id: Uuid,
        /// Percentage increase in walking speed.
        speed_percent: u8,
        /// Correlates the acknowledgement with this change.
        revision: u64,
    },
}
