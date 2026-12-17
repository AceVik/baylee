//! Player traffic. Commands are intents. They carry neither author nor outcome.
use crate::{Appearance, Character, ChatChannel, ChatMessage, Item, Npc, Point, Quest, Zone};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Gateway discovery.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Status {
    /// World protocol version.
    pub version: u16,
    /// All regions are assigned.
    pub online: bool,
}

/// Small, closed vocabulary of requests.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Command {
    /// Apply to the expected active deck only. Never accept a client stat total.
    Progress {
        /// Reject a stale choice after switching decks.
        slot: u8,
        /// Requested change.
        change: crate::rpg::Progress,
    },
    /// Request or change a fixed-price listing in town.
    Market(crate::MarketCommand),
    /// Persistent fellowship and one-use invitations.
    Guild(crate::GuildCommand),
    /// Activate a loadout outside combat.
    UseDeck(u8),
    /// Add owned cards to the active Expedition without discarding its choices.
    ExpandDeck {
        /// Expected current deck slot.
        slot: u8,
        /// Requested total, including the commander.
        size: u8,
    },
    /// Replace a private loadout with checked collection counts.
    SaveDeck {
        /// Loadout to edit.
        slot: u8,
        /// Catalogue order, or empty to restore the starter.
        counts: Vec<u8>,
    },
    /// Create a character while in the owner's roster.
    CreateNamed {
        /// Name validated by the realm.
        name: String,
        /// Previewed model.
        appearance: Appearance,
        /// Initial deck slot.
        starter: u8,
    },
    /// Enter with an existing owned character.
    Select(Uuid),
    /// Old unnamed creation request. Kept decodable so the realm can refuse
    /// it without dropping the player's connection. Use `CreateNamed`.
    Create {
        /// Appearance selected in the editor.
        appearance: Appearance,
        /// Adventure starter deck.
        starter: u8,
    },
    /// Walk to a point within the current zone.
    Move(Point),
    /// Collect a nearby reward from the character's own ground drops.
    Pickup(Uuid),
    /// Use the local exit.
    Travel,
    /// Speak to a nearby inhabitant.
    Talk(u16),
    /// Release only this session's active conversation with this speaker.
    EndDialogue(u16),
    /// Accept the quest from its giver.
    Accept(u16),
    /// Turn in the quest to its recipient.
    Complete(u16),
    /// Buy an item at the server's price.
    Buy {
        /// Nearby vendor.
        npc: u16,
        /// Stock key.
        item: Item,
    },
    /// Recall to town or use the personal portal at the landing site.
    TownPortal,
    /// Move, merge, split or swap an owned stack.
    MoveItem {
        /// Source slot.
        from: u8,
        /// Destination slot.
        to: u8,
        /// Amount to move.
        count: u8,
        /// Expected source item.
        item: Item,
    },
    /// Store worn gear in the selected slot.
    UnequipTo {
        /// Expected worn item.
        item: Item,
        /// Empty destination.
        slot: u8,
    },
    /// Sell bag contents to a nearby trader.
    Sell {
        /// Trader.
        npc: u16,
        /// Source slot.
        slot: u8,
        /// Quantity.
        count: u8,
        /// Expected item.
        item: Item,
    },
    /// Sell one spare card.
    SellCard {
        /// Trader.
        npc: u16,
        /// Catalogue index.
        index: u16,
    },
    /// Set an item slot. Repeating the same intent never toggles twice.
    Equip {
        /// Owned item.
        item: Item,
        /// Desired state.
        equipped: bool,
    },
    /// Invite a nearby public actor.
    Invite(Uuid),
    /// Answer the current invitation from this leader.
    Answer {
        /// Leader's avatar ID.
        leader: Uuid,
        /// One-use offer ID. Replies cannot approve a replacement offer.
        invitation: Uuid,
        /// Whether to join.
        accept: bool,
    },
    /// Leave the group.
    LeaveParty,
    /// Any free character may challenge a nearby enemy.
    Challenge(u16),
    /// Join or sit out a nearby ally's fight.
    Ready {
        /// A delayed answer cannot consent to a new challenge.
        check: Uuid,
        /// Whether to join the encounter.
        accept: bool,
    },
    /// Offer a private exchange or gift of items and gold.
    Barter {
        /// Public character ID of the intended recipient.
        with: Uuid,
        /// Owned assets offered by the proposer.
        give: crate::TradeSide,
        /// Requested assets, empty for a gift.
        receive: crate::TradeSide,
    },
    /// Answer one exact offer. Either side may cancel.
    Respond {
        /// Unique one-use proposal identifier.
        offer: Uuid,
        /// Only the recipient can accept.
        accept: bool,
    },
    /// Only the gateway can bind the public sender and the realm the audience.
    Chat {
        /// Local area or current group.
        channel: ChatChannel,
        /// Plain text. Never send this field to a worker or put it in a log.
        text: String,
    },
    /// Direct ground-plane heading, scaled to 100. Zero cancels movement.
    /// The worker sets the speed, clips against scenery and expires stale input.
    Steer(Point),
    /// Use one healing supply from a matching bag slot outside an encounter.
    Consume {
        /// Source slot.
        slot: u8,
        /// Expected item in the source slot.
        item: Item,
    },
    /// Challenge a nearby character to a friendly match.
    ChallengePlayer(Uuid),
    /// Answer this exact challenge from this character.
    AnswerDuel {
        /// Public character ID.
        challenger: Uuid,
        /// One-use invitation shown to the recipient.
        invitation: Uuid,
        /// Start a friendly table.
        accept: bool,
    },
    /// Change the current character's private friends list.
    Friend {
        /// Public character ID.
        player: Uuid,
        /// Add a connected character or remove an existing bookmark.
        add: bool,
    },
    /// Ask the realm to track a nearby hero. Manual movement cancels.
    Follow(Uuid),
    /// Ask to spectate the public match of this character.
    Watch(Uuid),
    /// Request a safe landing near this party member from town.
    Rally(Uuid),
    /// Travel to a visited region. Both the origin and landing point
    /// are resolved by the realm using the active world package.
    Waypoint(Zone),
}

/// Private, short-lived offer of an unscored table.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DuelInvitation {
    /// Different for every challenge, including rematches.
    pub id: Uuid,
    /// Public character identity of the other seat.
    pub challenger: Member,
}

/// Visible only to the person who can accept this roster change.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PartyInvitation {
    /// One-use invitation.
    pub id: Uuid,
    /// Public identity of the sending leader or solo applicant.
    pub leader: Member,
    /// Number of seats represented by the sender.
    pub size: u8,
}

/// Unique even if the party retries the same target immediately.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReadyCheck {
    /// Public character who made contact, irrespective of party rank.
    pub initiator: Uuid,
    /// Server countdown rounded up to seconds.
    pub seconds: u8,
    /// Opaque one-use ID.
    pub id: Uuid,
    /// Specific opponent.
    pub enemy: u16,
}

/// Private terms in the viewing character's perspective.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Trade {
    /// One-use offer ID.
    pub id: Uuid,
    /// The other trader's public character ID.
    pub other: Uuid,
    /// Assets the viewer would give up.
    pub give: crate::TradeSide,
    /// Assets the viewer would receive.
    pub receive: crate::TradeSide,
    /// Viewer proposed this exchange.
    pub outgoing: bool,
}

/// Information visible to other travellers.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Actor {
    /// Visible equipment only, never the contents of the bag.
    pub equipped: Vec<Item>,
    /// Character ID.
    pub id: Uuid,
    /// Gateway display name.
    pub name: String,
    /// Visible model.
    pub appearance: Appearance,
    /// Current position.
    pub at: Point,
    /// At a table.
    pub busy: bool,
}

/// Group status. The leader is the first member.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Member {
    /// Public avatar ID.
    pub id: Uuid,
    /// Display name.
    pub name: String,
    /// Current region.
    pub zone: Zone,
    /// Has agreed to the proposed challenge.
    pub ready: bool,
    /// Portrait ancestry, including across region boundaries.
    pub people: crate::People,
    /// Currently reserved for combat.
    pub battling: bool,
}

/// Visible participants only. Never advertises a table address or credential.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Arena {
    /// Additional reserved opponents in seat order.
    pub reinforcements: Vec<u16>,
    /// Online participants in seat order, by public character ID.
    pub players: Vec<Uuid>,
    /// Reserved opponent for `PvE`, absent for practice.
    pub enemy: Option<u16>,
}

/// A trail leading to the reciprocal gate of one neighbouring region.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Exit {
    /// Interaction point and landing place for arrivals.
    pub at: Point,
    /// Destination region.
    pub to: Zone,
    /// Walk beyond the gate to this point to cross on foot. Coincides with
    /// `at` for older packages where the gate requires explicit travel.
    pub edge: Point,
}

impl Exit {
    /// Radius of the automatic handoff, in decimetres.
    pub const CROSSING: i64 = 15;

    /// The actual walking target. On expanded roads the old arrival
    /// point is now a signpost, well short of the region boundary.
    #[must_use]
    pub fn trail_end(&self) -> Point {
        if !self.edge.within(Point::COMPACT) && !crate::near(self.at, self.edge) {
            self.edge
        } else {
            self.at
        }
    }

    /// True inside the boundary disc. An automatic handoff needs
    /// a step into this disc from outside and a distinct entrance.
    #[must_use]
    pub fn at_crossing(&self, at: Point) -> bool {
        at.distance_squared(self.edge) <= Self::CROSSING.pow(2)
    }
}

/// Full owner projection on entry or a change to the roster, area or progress.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Snapshot {
    /// Public links of this realm, including only regions in the loaded pack.
    pub routes: crate::RegionMap,
    /// Only visible enemies with custom settings need an entry.
    pub enemy_setup: Vec<(u16, crate::EnemySetup)>,
    /// Visible enemy id, level, personal victory XP and world life at risk.
    pub enemy_rpg: Vec<(u16, u8, u32, u8)>,
    /// Region of the current goal. Remains stable while an enemy respawns.
    pub quest_zone: Option<Zone>,
    /// Additional modular props selected by the realm.
    pub scenery: Vec<crate::Prop>,
    /// Validated footprints shared by the region map and 3D masonry.
    pub obstacles: Vec<crate::Footprint>,
    /// Personal character.
    pub me: Character,
    /// Public local actors, including self.
    pub actors: Vec<Actor>,
    /// Visible local inhabitants.
    pub npcs: Vec<Npc>,
    /// Primary gate for the current region.
    pub exit: Point,
    /// All local crossings including the primary gate.
    pub exits: Vec<Exit>,
    /// Offered or active story quest.
    pub quest: Option<Quest>,
    /// Current group in leader-first order, empty while solo.
    pub party: Vec<Member>,
    /// Active encounters in this region.
    pub arenas: Vec<Arena>,
    /// Pending group invitation.
    pub invitation: Option<PartyInvitation>,
    /// Pending encounter NPC. Ready is required for a party.
    pub proposal: Option<ReadyCheck>,
    /// Only the two parties see an outstanding exchange.
    #[serde(default)]
    pub trade: Option<Trade>,
    /// Waiting for an assigned encounter to settle.
    pub battling: bool,
    /// Zone is recovering or unavailable.
    pub paused: bool,
}

/// Display-safe message keys.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Notice {
    /// Move closer.
    TooFar,
    /// Content or action no longer available.
    Unavailable,
    /// Insufficient gold.
    Poor,
    /// Already claimed.
    Owned,
    /// Quest prerequisites missing.
    Objective,
    /// Group unavailable or wrong leader.
    Party,
    /// Pending combat.
    Busy,
    /// Temporary service failure.
    Interrupted,
    /// Team victory.
    Victory,
    /// Opposing team won.
    Defeat,
    /// Table draw.
    Draw,
    /// Purchase confirmed.
    Purchased,
    /// Merchant paid the character.
    Sold,
    /// No available bag slot or space in a stack.
    BagFull,
    /// The gear or card has been collected and saved.
    PickedUp,
    /// Quest turned in.
    Completed,
    /// Party invitation sent to another player.
    Invited,
    /// Both inventories committed.
    Exchanged,
    /// Empty, excessively long or unsafe text.
    ChatInvalid,
    /// Wait for the next send allowance.
    ChatLimited,
    /// The requested change would leave an illegal active list.
    DeckConflict,
    /// Waiting for the opponent.
    DuelSent,
    /// Invitation refused.
    DuelDeclined,
    /// Practice victory.
    DuelWon,
    /// Practice loss.
    DuelLost,
    /// Practice draw.
    DuelDraw,
    /// No eligible public match is available.
    WatchUnavailable,
    /// Rally conditions or safe landing requirements were not met.
    RallyUnavailable,
}

/// Public movement delta for a single avatar.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Position {
    /// Avatar ID.
    pub id: Uuid,
    /// Current location.
    pub at: Point,
}

/// Movement delta for an authored inhabitant.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NpcPosition {
    /// Content ID.
    pub id: u16,
    /// Current location.
    pub at: Point,
}

/// Server-to-client updates. This can carry a credential, so never log it.
#[derive(Clone, Serialize, Deserialize)]
pub enum Event {
    /// Town listings with private ownership markers and unclaimed proceeds.
    Market(crate::MarketView),
    /// Guild projection private to this character.
    Guild(crate::GuildView),
    /// Private choice of avatars on subsequent visits.
    Roster(Vec<crate::Hero>),
    /// No character yet.
    Create,
    /// State replaces all previous projections.
    View(Box<Snapshot>),
    /// Moving actors only.
    Motion {
        /// Ignore late deltas after travel.
        zone: Zone,
        /// Moving players.
        actors: Vec<Position>,
        /// Moving NPCs.
        npcs: Vec<NpcPosition>,
    },
    /// The requested conversation is now available.
    Dialogue(u16),
    /// A remembered encounter, sent only to the current interlocutor.
    Reunion {
        /// Local inhabitant.
        id: u16,
        /// A short, server-selected personal aside.
        greeting: crate::Words,
    },
    /// Display-safe status.
    Notice(Notice),
    /// Live text for an authenticated member of the audience.
    Chat(ChatMessage),
    /// Only the assigned player receives this ticket over their session.
    Seat {
        /// Gateway table ID.
        game: String,
        /// Secret seat credential.
        token: String,
        /// Seat number.
        seat: u8,
        /// Public display information for this particular encounter.
        rival: crate::Rival,
        /// Other `PvE` opponents in seat order.
        reinforcements: Vec<crate::Rival>,
    },
    /// Replace the line of an open conversation without opening a new one.
    Greeting {
        /// Speaker currently addressing this player.
        id: u16,
        /// Validated bilingual speech. Never a URL or voice asset selector.
        greeting: crate::Words,
    },
    /// A pending friendly challenge or its cancellation.
    DuelInvitation(Option<DuelInvitation>),
    /// Gateway-only response. The viewer must still redeem a watch ticket.
    Watch {
        /// Canonical game ID, never a private seat token.
        game: String,
    },
    /// Private bookmarks. Never sent to a different character.
    Friends {
        /// Recipient.
        me: Uuid,
        /// Saved names and live availability.
        entries: Vec<crate::Friend>,
    },
}
