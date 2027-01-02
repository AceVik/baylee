use super::{HandSharingRule, LoopPolicy, SeatOpening, SeatSupplies, StartingCounters};
use serde::{Deserialize, Serialize};

/// Per-game house rules (versioned with the preset).
///
/// House rules genuinely are a bag of independent toggles.
#[allow(clippy::struct_excessive_bools)]
#[derive(Clone, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct HouseRules {
    /// Play with shared turns, team combat and shared totals (CR 805, 810).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub two_headed_giant: bool,
    /// First mulligan is free (default).
    pub mulligan_free_first: bool,
    /// Explicit house-rule count; absent preserves the legacy first-free flag.
    #[serde(default)]
    pub free_mulligans: Option<u8>,
    /// Counters seeded on configured battlefield cards, before play.
    #[serde(default)]
    pub starting_counters: Vec<StartingCounters>,
    /// Endless-loop policy.
    pub loop_policy: LoopPolicy,
    /// Per-decision timeout in seconds, one allowance for every question a
    /// seat is asked — priority, attackers, a discard, an opening hand
    /// alike. Default 180, three minutes (owner, 08.10.2026; it was 600).
    /// `0` = no decision clock.
    pub decision_timeout_secs: u32,
    /// Reconnect window before AI takes over a seat (default 60 s).
    pub reconnect_window_secs: u32,
    /// Optional explicit starting seat for controlled games. `None` chooses
    /// uniformly from the preset's seeded RNG. Missing on an old record keeps
    /// the historical seat 0; new random starts serialize as `null`.
    #[serde(default = "legacy_starting_player")]
    pub starting_player: Option<u8>,
    /// Remove an optional trigger when an empty target answer is proved to
    /// have no effect and no follow-up question. New games enable this; a
    /// record without the field keeps its historical target questions.
    #[serde(default)]
    pub auto_discard_empty_optional_triggers: bool,
    /// Anti-tell: auto-passes fire with normalized random delay.
    pub timing_normalization: bool,
    /// Allow opponent-approved takebacks.
    pub takebacks: bool,
    /// Allow players to vote on time extensions (AI always accepts).
    pub time_extension_votes: bool,
    /// Ask a player whose triggers differ what order they go on the stack
    /// in (CR 603.3b); without it the timestamps decide.
    ///
    /// Off unless a table says so, which real tables do
    /// ([`Self::for_a_table`]), and off in a training or evaluation preset,
    /// so that the net's numbers and records stay what they are. A record
    /// without the field keeps its timestamps, and writing a game with the
    /// rule off writes exactly what it wrote before the field existed.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub order_triggers: bool,
    /// Ask the controller of an attacker with trample blocked by two or more
    /// creatures how its damage is divided (CR 702.19b); without it each
    /// blocker takes lethal damage in declaration order and the rest goes
    /// past them.
    ///
    /// Set and stored exactly as [`Self::order_triggers`], for the same
    /// reason: only a table asks, and a game with the rule off writes and
    /// hashes what it did before the field existed.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub divide_trample: bool,
    /// Spend colorless mana on a generic cost before colored mana, where the
    /// engine chooses which pool units pay; without it the generic remainder
    /// takes white, blue, black, red, green and colorless last. Colored mana
    /// pays everything colorless mana pays, so a player whose pool holds both
    /// keeps the colors for what comes next (report 01a23ea4, 06.12.2026).
    ///
    /// On at a new table ([`Self::new_table`]) and a ranked duel
    /// ([`Self::ranked`]) only. [`Self::for_a_table`] leaves it off, because
    /// certified challenge packages and the Tower are built on it, and so
    /// does every training or evaluation preset. A record without the field
    /// reads it as off and replays its payments unit for unit, and a game
    /// with it off writes and hashes what it did before the field existed.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub colorless_pays_generic_first: bool,
    /// "Let the stack resolve" (`PriorityHold::UntilStackEmpty`) remembers
    /// the stack objects it lets through, and anything else on the stack
    /// wakes the seat, even at the same depth: a creature spell replaced by
    /// its own enters trigger is a new object to answer (owner's QA protocol
    /// of 06.12.2026, #15, where F6 let Thassa's Oracle's trigger resolve
    /// unasked). Without it only a deeper stack wakes the seat.
    ///
    /// On and off exactly as [`Self::colorless_pays_generic_first`]: a record
    /// with a hold replays its automatic passes as they were.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub stack_hold_tracks_objects: bool,
    /// The rules revision this game plays by ([`RULES_REVISION`] for a new
    /// table and a ranked duel). A rule or card fix that changes play is
    /// written for a revision, and a game below it keeps the old reading, so
    /// a record replays as it was played and the trained AI's data keeps its
    /// meaning (owner, 07.12.2026). Absent on every record from before it,
    /// which reads 0, and never written as 0.
    ///
    /// Off (0) in [`Self::default`] and [`Self::for_a_table`] for the same
    /// reason as [`Self::colorless_pays_generic_first`]: a build that does not
    /// know a revision (a frozen Tower worker, a retained challenge executor)
    /// must not be named as playing by it.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub rules_revision: u16,
    /// Whether and how teammates may voluntarily share their hands (#265).
    ///
    /// Defaults to [`HandSharingRule::Allowed`] and is omitted on the wire and
    /// in records when at its default, so existing presets and hashes stay
    /// byte-identical.
    #[serde(default, skip_serializing_if = "HandSharingRule::is_default")]
    pub hand_sharing: HandSharingRule,
    /// Private, frozen opponent-policy seed for an official challenge. Independent
    /// of the shuffle seed and every attempt's public game ID. Its presence also
    /// requires untimed play without stand-ins, takebacks or adaptive house search.
    /// Absent on ordinary presets and old records, preserving their wire bytes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub challenge_policy_seed: Option<u64>,
    /// Two-person rated table. Disconnection expires in a concession and
    /// the house may never play a ranked chair.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub ranked_duel: bool,
    /// Per-seat opening overrides for custom modes. Empty preserves ordinary
    /// seven-card openings and the table's free-mulligan policy, including old
    /// serialized presets and replay hashes.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub opening: Vec<SeatOpening>,
    /// Original custom-mode potions and starting tokens. Ordinary presets omit
    /// this field; no public table command can purchase or award supplies.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub supplies: Vec<SeatSupplies>,
    /// Frozen references admitted only by the matching compiled rule pack.
    /// Absent preserves ordinary presets and historical record bytes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rule_pack: Option<super::RulePackSetup>,
    /// Optional tactical-puzzle scenario overrides. Omitted on ordinary, ranked,
    /// and Tower presets so wire bytes and replay hashes remain identical.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scenario: Option<super::ScenarioSetup>,
    /// Seats that play on the idle guard instead of the decision clock, in
    /// ascending order: at a ranked duel, a person facing an AI account
    /// (owner, 02.12.2026). Such a seat is shown no clock, and only a
    /// question it leaves unanswered for [`IDLE_GUARD_SECS`] ends its game,
    /// as an expired clock would. Ranked duels only; empty everywhere else
    /// and then omitted, so other presets and record hashes keep their bytes.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub idle_guard_seats: Vec<u8>,
    /// Private seat-ordered Adventure opening effects. Ordinary tables
    /// and all historical presets retain their exact serialization.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub adventure: Vec<super::AdventureStart>,
    /// The modes this table plays beside its game type, so that a record, a
    /// watcher and a seat can say them. Omitted without one: every other
    /// preset and record keeps its bytes. Never at a ranked duel.
    #[serde(default, skip_serializing_if = "super::TableModes::is_none")]
    pub modes: super::TableModes,
    /// The planar deck of a table with [`super::TableModes::planechase`],
    /// sorted by card and not in playing order: the engine shuffles it. The
    /// cards themselves and not only their sets, because a later build that
    /// finished more planes still replays the deck this game was played with.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub planar_deck: Vec<super::DeckEntry>,
    /// Public rules of a specialized table, absent on every ordinary preset.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub game_type: Option<super::SpecialGameType>,
}

/// Seconds a seat has to answer one question unless the table says
/// otherwise: three minutes (owner, 08.10.2026). The gateway's default
/// clock (`clock::PRESETS[0]`) is the same number, and a test there holds
/// the two together.
pub const DEFAULT_DECISION_SECS: u32 = 180;

/// Seconds a seat has to answer one question at a ranked duel: five
/// minutes, because three were too few for new players (owner,
/// 02.12.2026). A single host's engine counts it from the preset; Baylee
/// Central counts the same number for a replicated duel (its
/// `clock::policy::DECISION_MS`), and the engines' test of Central's wire
/// holds the two together.
pub const RANKED_DECISION_SECS: u32 = 300;

/// Seconds a seat on the idle guard ([`HouseRules::idle_guard_seats`]) may
/// leave one question unanswered before its game ends: thirty minutes, a
/// player who walked away rather than one who is thinking (owner,
/// 02.12.2026).
pub const IDLE_GUARD_SECS: u32 = 1800;

/// How long the players of a ranked duel have to come back after its server
/// restarted, in seconds from when it is ready again: longer than
/// [`HouseRules::reconnect_window_secs`], because nobody at the table went
/// away, and one of them may hear of it sooner than the other (PM,
/// 29.12.2026). A client dials at least as long.
pub const RETURN_SECS: u32 = 300;

/// The rules revision a new table and a ranked duel play by
/// ([`HouseRules::rules_revision`]). Each step names what it changed:
///
/// - 1 (07.12.2026): a counter line without a subject of its own in a
///   targeted chain goes on its source (Nurturing Pixie); a "may search"
///   under Opposition Agent asks the searcher first; Urza's Saga finds an
///   artifact by its mana cost; Tetsuko Umezawa, Fugitive's "can't be
///   blocked" is a restriction read as blockers are declared, against
///   power and toughness after counters; a trigger that will be taken off
///   for want of a legal target (CR 603.3d) is not offered for ordering; a
///   discard after a loot, a connive or "each player discards" is asked as
///   a discard question; Thieves' Tools and Stature, Size Shifter read
///   "can't be blocked" the way Tetsuko does; a miracle card is revealed
///   as it is drawn and its trigger, on the stack, asks the cast (CR
///   702.94a, report 01a2357a), where before the cast was offered at the
///   next priority round to end on an empty stack; a commander's owner is
///   asked whether it goes to the command zone instead (CR 903.9b) also
///   when it would be drawn, found by a tutor for the hand, put back from
///   the hand onto or under the library, kept from a look at the library,
///   taken back after a mill, chosen from exile by a wish, sent back from
///   exile beside a linked pick, chosen for a bounce land, or returned to pay a
///   cost (ninjutsu, "return … to its owner's hand" in an ability's, a
///   spell's or an attack's cost), where before it went where the effect
///   or the cost said; and "if you control a commander"
///   counts any commander on the battlefield its player controls, an
///   opponent's taken one too (CR 903.3d), where before only their own.
/// - 2 (15.12.2026): a rebounding card's owner is asked at their upkeep
///   whether to cast it (CR 702.88a, "you may cast"; report 01a27b0ee69b),
///   and a suspended card's owner as its last time counter is removed (CR
///   702.62a, "you may play it … if able"), where before the cast began at
///   once.
/// - 3 (17.12.2026): Arcane Denial, a stub below it, plays its printed
///   rules (its stub stays in `crates/cards/src/legacy` for the training
///   encoding of earlier revisions). Mindbreak Trap and Inga and Esika join
///   the pool in the same release, ungated (a new card plays the same at
///   every revision): a card added to the pool shifts the training
///   vocabulary of every revision, so converted shards change although
///   every record replays.
///   Mana remembers whether a creature made it at every revision (Inga and
///   Esika's "mana from creatures"); from revision 3 the fact is part of
///   the mana's provenance hash, below it left out, so no record's hash
///   moves.
///   Lion Sash's "if it was a permanent card" asks for one of the six
///   permanent types (CR 110.4a) and its +1/+1 counter goes on the Sash
///   (report 01a26eb2), where before every card exiled this way took the
///   counter in exile and the Sash never grew.
///   The full codegen run of 17.12.2026 (Card-Forge 2e249914d01) plays
///   65 pool cards differently, through the current reader. Seven
///   counter lines go on their source (Nurturing Pixie's rule: Memory
///   Worm, Olivia Voldaren and five more). Mesmeric Fiend and Tayam,
///   Luminous Enigma are read in full. Not Dead After All and Reality
///   Scramble become stubs, because upstream respelled their scripts. The
///   rest take the reader rules written since their files were. Each keeps
///   its old definition in `crates/cards/src/legacy`.
/// - 4 (18.12.2026): when one cost or one resolution returns several
///   commanders (Gush's "return two Islands", an overloaded Cyclonic Rift),
///   their owners answer CR 903.9b's question in APNAP order (CR 101.4,
///   616.1). Before, they answered in the order the permanents were chosen
///   or moved. A commander that an exile replacement sends
///   to exile (unearth, "exile it instead if it would leave the
///   battlefield") is no longer asked, by a cost or by a resolution. The
///   replacement wins in either order (CR 616.1f, 614.5), so the
///   commander is exiled and CR 903.9a's question follows. Before, a yes
///   sent it to the command zone past the exile. A cast that is reversed
///   after a player left the game meanwhile (an owner conceding while
///   asked about their commander) is still rewound in full and then keeps
///   the leaving (CR 104.3a, 800.4a). Before, the rewind to the start of the
///   cast took it back.
/// - 5 (19.12.2026): Replenish returns every enchantment card, Auras among
///   them, each attached to something its controller chooses before any of
///   them enters (CR 303.4f); an Aura with nothing legal to enchant stays in
///   the graveyard (CR 303.4g). Before, it left every Aura there.
///   Rowen and Primitive Etchings, stubs below it, play their printed rules.
///   Each keeps its old definition in `crates/cards/src/legacy`.
///   The seven Esika cards and sixteen more join the pool in the same
///   release, ungated, so converted shards change as for revision 3; so do
///   the two fixes that let a card found face down in exile be played, which
///   no record from before them reaches.
///
/// - 6 (20.12.2026): Final Fortune and Grand Abolisher acquire their
///   abilities. Searching another player's library now has its own journal
///   event so that only a search of one's own library triggers Archivist
///   of Oghma and Wan Shi Tong, Librarian. Earlier games keep the stubs,
///   original event and broader trigger.
///   An ability that ends in "Do this only once each turn" (The Reaper, King
///   No More) no longer triggers once its source's controller has taken the
///   action that turn (CR 603.2h), and a new controller of the source has
///   the action to take. Before, it triggered again, asked for its targets
///   and did nothing, for whoever controlled it.
///   72 cards played in part and 74 stubs take the reader's full version
///   (`docs/cards/set-progress.md`, 22. and 23.12.2026); earlier games keep their
///   old definitions.
///   A delayed "sacrifice it" on 27 cards is done only by the player who
///   controls the ability, and only while they control the permanent (CR
///   701.21a); before, whoever controlled it by then sacrificed it. The
///   tokens of four cards end themselves by an ability of their own. Six
///   cards got back a word their script leaves out, 24 ask their "you may"
///   once instead of twice, Redcap Melee counts a token as a permanent, three
///   show the table only the cards their player takes from a look at the
///   library, Kalitas, Bloodchief of Ghet asks whether the creature died, and
///   Timeless Witness is complete (`docs/protocol/rules-revision.md` §"Rules
///   revision"). Each keeps its old definition.
///   The cards that one instruction moves, all of a zone (Synod Sanctum) or
///   several targets (Ever After, Return to the Ranks, Brought Back), enter
///   together, so an Aura among them can't enchant another (CR 303.4f), and
///   "this way" counts a card that had to choose first. Before, each entered
///   on its own. The order of entry is asked where it can matter: two arrivals
///   of the player have something to settle, or their timestamps decide
///   between two static abilities (CR 613.7m). Before, one arrival with a
///   choice was enough, and static abilities alone never were. What a return
///   says of a card that then can't enter is over; before, it waited for the
///   next permanent that card became.
///   A filter that compares a creature with the greatest power or toughness
///   among creatures (Topple) uses a negative one as it is (CR 107.1b), so a
///   lone -1/3 has the greatest power. Before, the greatest was never below 0
///   and no such creature had it.
///   "Whenever you scry" hears how many cards were looked at (Celeborn the
///   Wise), which a small library makes fewer than the scry asked for;
///   before, it heard the number asked for.
///   Redeem and Serene Sunset prevent the damage of each of their targets;
///   before, of the first one alone.
///   What an effect says a creature can't do (attack, block, be blocked)
///   outlives the loss of the creature's abilities (CR 613.11): Retro-Mutation
///   keeps its creature at home. Before, the effect that took the abilities
///   took the restriction too.
///   Ogre Marauder and Johan gain the sentence as an ability and lose it with
///   the others; earlier games keep the definitions that state it as a rule.
///   The damage of one sentence ("2 damage to any target and 3 damage to you",
///   "each of those creatures deals damage equal to its power") is one event
///   (CR 120.4), and "whenever this creature deals damage" or "is dealt
///   damage" triggers once for it. Before, each instruction, each creature and
///   each recipient was its own.
///   "If its prowl cost was paid" and evoke's sacrifice ask for the card's own
///   alternative cost (CR 118.9). Before, the cost Omniscience offers counted.
///   "If it has a counter on it" of a source that left, and "an equipped
///   creature dies", read the permanent as it left the battlefield (CR 603.10a,
///   608.2h). Before, they read the card where it went.
///   "May search" is asked before the search begins. Who declines has not
///   searched: nobody sees the library, it is not shuffled, and nothing that
///   waits for a search triggers. Before, the search began unasked and could
///   end with nothing found.
///   "Another target", "each other", "Goblin creature" and "you control" leave
///   out what they say on more cards, a haste or an animation with no
///   printed end outlasts the turn (CR 611.2a), and "sacrifice it" is said to
///   the ability's controller, who can sacrifice only what they control
///   (CR 701.21a). "Tap any number of untapped creatures you control" taps
///   every one chosen; before, all of them counted and only the first was
///   tapped. Earlier games keep the old definitions of all of them.
///   A spell or an activated ability with "for each opponent, up to one
///   target … that player controls" asks opponent by opponent (CR 601.2c).
///   Before, one question took several of one opponent's. A trigger with
///   those words, which always asked so, keeps for which opponent each
///   target was chosen: under another player's control it is illegal, and a
///   copy's new target is the same opponent's.
///   A trigger on counters being put knows how many were, a "may" about a
///   time counter on a card in exile is asked, and a blocker that dies was
///   blocking (CR 603.10a). Before, there was no number, no question and no
///   such blocker. A card exiled with time counters by something else than
///   its own suspend action is shown as suspended (CR 702.62b).
///   A capture, a repetition or a change of target group inside a branch of
///   another one keeps its own place, so Last Light of Durin's Day searches
///   for its Dragon once it is sacrificed. Before, the inner one ended the
///   outer one and did nothing.
///   What enters is asked about under the rules on triggering that stand right
///   after it entered (CR 603.2, 603.6a). Before, the rules that stood as the
///   triggers were collected decided, also those that came later.
///   In a game with a card that moves "all cards that were put there this
///   turn" (Thrilling Encore, Myojin of Grim Betrayal, Supper for Spiders) the
///   moves of the turn are part of the state's hash. Before, they were read
///   and not hashed.
///   A card in a graveyard that waits for a creature to die (Nether Traitor,
///   Bridge from Below) has to have been there right before (CR 603.10a).
///   Before, a card that died together with the creature, and ahead of it,
///   triggered too.
///   A card that was given cycling is cycled like one that has it printed: "when
///   you cycle" triggers for it (CR 702.29c). Before, it did not.
///   "This ability triggers only once each turn" behind two events ("when
///   MACH-1 enters and whenever you gain life", Moonstone Harbinger's
///   "whenever you gain or lose life") is one ability with one limit. Before,
///   each event had an ability and a limit of its own. Both cards keep their
///   old definition in `crates/cards/src/legacy`.
///   A card an instruction puts onto the battlefield is "it" in the rest of the
///   sentence also while something about its entry is still to be settled
///   (Vivien's Invocation beside Winding Constrictor; before, the damage was
///   the power of the card before it entered, without Gaea's Anthem), and the
///   owner of a token that is no more is still known (Dead Man's Chest on a
///   token; before, no card was exiled).
///   Of a spell that chooses several modes, each mode sees only its own
///   target (Cosmium Confluence: "this creature" of one mode is not the land
///   another mode targets), and a branch inside a mode keeps that mode's.
///   Before, a mode without a target saw the last one's.
///   A cost that puts a counter where none can be put cannot be paid
///   (CR 118.3). Before, it was paid with nothing.
///   "Sacrifice this" is only ever the permanent the ability came from
///   (CR 400.7), and asks nothing. Before, the card that came back was
///   offered for sacrifice too.
///   What is destroyed at once, by state-based actions or as several targets
///   of one instruction, is judged as it was before any of it went (CR 608.2f,
///   704.3), and a permanent's controller chooses among several replacements
///   of its destruction, umbra armor among them (CR 616.1). Before, the
///   targets went one by one and the order of the replacements was fixed.
///   "Destroyed this way" and what is remembered of an instruction are what
///   it did itself: neither what a permanent that left had held in exile nor
///   the Aura that was destroyed in its creature's place. Before, both counted.
///   "Sacrifice them at the beginning of the next end step", said of tokens
///   (Kiki-Jiki, encore), is one ability on the stack about all of them
///   (CR 603.7). Before, the tokens went as the step began.
///   "Each creature that dealt damage to it" asks about the creature that died,
///   though its card is back before the ability resolves (CR 400.7). Before,
///   nothing had dealt damage to the one that came back.
///   What replaces the mana of a tap (CR 106.12b) sees all the ability makes,
///   once each, in the player's order (CR 616.1). Before, each type was
///   replaced as it came, in the order the effects began, and a cost could be
///   refused for what the lands' own words say they make.
///   What the state asks a player (these, the order of counters) is asked
///   again from the board another player left behind. Before, it stood.
/// - 7 (24.12.2026): Aggressive Sabotage targets any player, its caster too,
///   and Covetous Elegy's Treasures enter tapped, as both print. Before, only
///   an opponent could be targeted and the Treasures entered untapped. Where each
///   player chooses what they keep and the rest is sacrificed or destroyed, that
///   happens at once after the last choice (CR 101.4): Covetous Elegy, Divine
///   Reckoning, Keldon Firebombers, Limited Resources, Planetary Annihilation,
///   Razia's Purification and Single Combat. Before, one player's rest went before
///   the next player was asked. Earlier games keep the old definitions in
///   `crates/cards/src/legacy`.
///   A life gain that became draws which ask something is settled, with every
///   gain behind it, before losses are looked for (CR 704.3). Before, a player
///   at 0 or less lost while their own gain still waited.
///   A spell cast for free out of a hand, a graveyard or exile is asked side
///   by side whether it qualifies (CR 601.3e). Before, the front was.
///   A second ward leaves a spell alone that the first has countered (CR
///   701.6a). Before, it asked for its price and countered the card again.
///   The lands of Will Riker, First in the Field are sacrificed by one delayed
///   trigger (CR 603.7), not by one for each of them.
///   An ability that would ask a player who has left ten thousand times and
///   more goes on to its end (CR 608.2c). Before, the rest of it was lost.
///   What an effect returned to the battlefield is found by the rest of that
///   effect (CR 400.7j), also where several cards enter together or the card
///   asks something as it enters. Before, "put a +1/+1 counter on each of
///   them" and "sacrifice it at the beginning of the next end step" missed
///   those cards.
/// - 8 (29.12.2026): a target is anybody's where the card does not say whose:
///   A Good Day to Die, Clavileño, First of the Blessed, Dueling Coach, Epic
///   Fight (the creature it doubles), Firefright Mage, Invasion of Segovia (its
///   back face), Kenku Artificer, Konstrari Charm (its counters), Nori, Teller
///   of Tales, Spirit Bonds and Szarel, Genesis Shepherd. Before, the player
///   could choose only among their own. Earlier games keep the old definitions
///   in `crates/cards/src/legacy`. And what leaves the battlefield is asked
///   about as it was right before (CR 603.10a): an ability it was given for
///   good or perpetually, one given by a permanent or under a condition that
///   ended with that very departure, one shared with its soulbond partner, and
///   "triggers an additional time" count still. Before, these were gone when
///   the triggers were collected.
/// - 9 (30.12.2026): putting a card from your hand under your library
///   stays private unless the instruction calls for a reveal. Rebellious
///   Captives puts its own counters on itself before earthbending. Charred
///   Graverobber costs two black mana and three generic mana to escape.
///   Damage checks distinguish the dealer from the recipient. Survival uses
///   the last tapped state. Optional triggers can require a target before
///   the decision on resolution. See the revision list in docs/protocol.md
///   for the affected cards, choices and other corrected instructions.
/// - 10 (02.01.2027): suspend's two triggered abilities and rebound's use the
///   stack (CR 702.62a, 702.88a). Before, the time counter went, and the
///   card was offered, as the upkeep began, and nobody could respond. "You
///   may mill" more cards than the library holds is not offered
///   (CR 701.17b). Before, a yes milled what there was. Tokens made "for
///   each" of several permanents come together for each player. A spell
///   somebody took over does not rebound (CR 702.88a). "Every creature type"
///   and the types to choose from are those of CR 205.3i and 205.3m; before,
///   Chicken and Cloud were among them.
///
/// A branch that keeps a revision's old behaviour is marked
/// `COMPAT(rules_revision N):`, so `rg 'COMPAT\('` finds them all.
pub const RULES_REVISION: u16 = 10;

#[allow(clippy::trivially_copy_pass_by_ref)] // serde's `skip_serializing_if` hands a reference
const fn is_zero(value: &u16) -> bool {
    *value == 0
}

#[allow(clippy::unnecessary_wraps)] // Serde's field default must match the optional field.
fn legacy_starting_player() -> Option<u8> {
    Some(0)
}

impl Default for HouseRules {
    fn default() -> Self {
        Self {
            two_headed_giant: false,
            mulligan_free_first: true,
            free_mulligans: None,
            starting_counters: Vec::new(),
            loop_policy: LoopPolicy::default(),
            decision_timeout_secs: DEFAULT_DECISION_SECS,
            reconnect_window_secs: 60,
            starting_player: None,
            auto_discard_empty_optional_triggers: true,
            timing_normalization: true,
            takebacks: false,
            time_extension_votes: true,
            order_triggers: false,
            divide_trample: false,
            colorless_pays_generic_first: false,
            stack_hold_tracks_objects: false,
            rules_revision: 0,
            hand_sharing: HandSharingRule::default(),
            challenge_policy_seed: None,
            ranked_duel: false,
            opening: Vec::new(),
            supplies: Vec::new(),
            rule_pack: None,
            scenario: None,
            idle_guard_seats: Vec::new(),
            adventure: Vec::new(),
            modes: super::TableModes::default(),
            planar_deck: Vec::new(),
            game_type: None,
        }
    }
}

impl HouseRules {
    pub(super) fn validate_seat_resources(
        &self,
        seats: usize,
        format: super::FormatId,
    ) -> Result<(), super::PresetError> {
        if !super::opening::valid_list(&self.opening, seats, self.rule_pack.is_some()) {
            return Err(super::PresetError::SeatOpening);
        }
        if !super::supplies::valid_list(&self.supplies, seats, format == super::FormatId::Custom) {
            return Err(super::PresetError::StartingSupplies);
        }
        if self
            .rule_pack
            .as_ref()
            .is_some_and(|pack| !pack.valid(seats, format == super::FormatId::Custom))
        {
            return Err(super::PresetError::RulePack);
        }
        let guarded = &self.idle_guard_seats;
        if !guarded.is_empty()
            && (!self.ranked_duel
                || !guarded.is_sorted_by(|a, b| a < b)
                || guarded.iter().any(|&seat| usize::from(seat) >= seats))
        {
            return Err(super::PresetError::IdleGuard);
        }
        if self.ranked_duel && !self.modes.is_none() {
            return Err(super::PresetError::RankedWithModes);
        }
        Ok(())
    }

    /// Whether `seat` plays on the idle guard rather than the decision clock
    /// ([`Self::idle_guard_seats`]).
    #[must_use]
    pub fn idle_guarded(&self, seat: u8) -> bool {
        self.idle_guard_seats.contains(&seat)
    }

    /// The rules of a game played at a table, by people or language models:
    /// the defaults, with the questions [`Self::default`] leaves out of a
    /// training or evaluation game because the net cannot be asked them.
    #[must_use]
    pub fn for_a_table() -> Self {
        Self {
            order_triggers: true,
            divide_trample: true,
            ..Self::default()
        }
    }

    /// Rules shared by ranked registration and both independently started engines.
    ///
    /// Exactly one free mulligan, whatever the format (owner, 06.12.2026):
    /// a ranked duel was a two-player game with none, which read as
    /// tournament rules and cost a card for every mulligan.
    #[must_use]
    pub fn ranked() -> Self {
        Self {
            ranked_duel: true,
            mulligan_free_first: true,
            free_mulligans: Some(1),
            loop_policy: LoopPolicy::CompRulesDraw,
            time_extension_votes: false,
            decision_timeout_secs: RANKED_DECISION_SECS,
            colorless_pays_generic_first: true,
            stack_hold_tracks_objects: true,
            rules_revision: RULES_REVISION,
            ..Self::for_a_table()
        }
    }

    /// Whether these are the ranked rules [`Self::ranked`] gives, or the ones a
    /// duel bound before 06.12.2026's changes still carries (no free
    /// mulligan, colorless mana paid last, a stack hold that counts only the
    /// depth, rules revision 0): a game in flight across that deploy is
    /// placed again, and recovered, under the rules it began with. So is a
    /// duel bound under an earlier rules revision than [`RULES_REVISION`].
    #[must_use]
    pub fn is_ranked(&self) -> bool {
        let before = Self {
            mulligan_free_first: false,
            free_mulligans: Some(0),
            colorless_pays_generic_first: false,
            stack_hold_tracks_objects: false,
            rules_revision: 0,
            ..Self::ranked()
        };
        let at_current_revision = Self {
            rules_revision: RULES_REVISION,
            ..self.clone()
        };
        *self == before
            || ((1..=RULES_REVISION).contains(&self.rules_revision)
                && at_current_revision == Self::ranked())
    }

    /// The ranked rules for a duel whose seats in `ai_seats` (one bit per
    /// seat, bit 0 for seat 0, as Baylee Central names them) are AI
    /// accounts: a person facing an AI plays on the idle guard, while the AI
    /// and two people keep the decision clock (owner, 02.12.2026).
    #[must_use]
    pub fn ranked_with_ai_seats(ai_seats: u8) -> Self {
        let ai = |seat: u8| ai_seats & (1 << seat) != 0;
        Self {
            idle_guard_seats: (0..2).filter(|&seat| !ai(seat) && ai(1 - seat)).collect(),
            ..Self::ranked()
        }
    }

    /// Rules for a newly created ordinary table. Keep the legacy constructors
    /// stable for recorded games and certified challenge packages.
    #[must_use]
    pub fn new_table() -> Self {
        Self {
            loop_policy: LoopPolicy::Off,
            colorless_pays_generic_first: true,
            stack_hold_tracks_objects: true,
            rules_revision: RULES_REVISION,
            ..Self::for_a_table()
        }
    }

    /// Number of opening redraws that cost no cards.
    #[must_use]
    pub fn free_mulligan_count(&self) -> u8 {
        self.free_mulligans
            .unwrap_or(u8::from(self.mulligan_free_first))
    }

    /// Effective opening rules for a seat, with the ordinary table defaults.
    #[must_use]
    pub fn opening_for(&self, seat: u8) -> SeatOpening {
        self.opening
            .iter()
            .find(|rule| rule.seat == seat)
            .copied()
            .unwrap_or(SeatOpening {
                seat,
                cards: 7,
                maximum_hand: 7,
                free_mulligans: self.free_mulligan_count(),
            })
    }
}
