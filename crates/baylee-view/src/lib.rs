//! The per-seat game view: the wire contract between a game host and a client.
//!
//! # Why this crate exists
//!
//! A client cannot recompute rules. Power/toughness after anthems, the name of
//! a copied permanent, the types of an animated land — all of that is the
//! result of the engine's layer projection (CR 613) and is *not* derivable from
//! the printed card. The view therefore carries **projected characteristics**,
//! not just a card reference.
//!
//! # Hidden information (CR 400.2)
//!
//! The view is built per seat and is the only thing that reaches a client.
//! Anything a seat may not know must be *unrepresentable* here, not merely
//! omitted by a caller:
//!
//! - Library contents are never present, only counts — except the ones a
//!   pending choice is holding in front of this seat, which arrive in
//!   [`PlayerView::looking_at`] and leave again with the question.
//! - Another seat's hand is only a count, with the same exception.
//! - A face-down permanent reveals its identity only to controllers who are
//!   entitled to look ([`PublicObject::card`] is `None` otherwise).
//!
//! # Layering
//!
//! This crate is deliberately free of the rules kernel: it depends only on
//! `baylee-core` id types plus `serde`. A client that renders
//! a duel needs the engine's choice taxonomy as well, but an application that
//! only *displays* game state (a spectator overlay, an MMO world showing a duel
//! in progress) needs nothing but this crate.
#![deny(unsafe_code)]
#![warn(missing_docs)]

pub use baylee_core::mana::ManaPayment;

mod administrator;
mod combat;
mod counters;
mod game_static;
mod log;
mod objects;
mod patch;
mod player_view;
mod seats;
mod seen;
mod shared_name;
mod shown_hands;
mod spectator;
mod statics_stream;
mod status;
mod turn;

pub use administrator::{
    ADMINISTRATOR_VERSION, AdministratorFrame, AdministratorLost, AdministratorReader,
    AdministratorSender, AdministratorView, AskedSeat, HiddenCard, HiddenSeat,
};
pub use combat::{AttackerView, BlockerView, CombatView, DEATHTOUCH_BIT};
pub use counters::{CounterEntry, CounterKind};
pub use game_static::{Finish, GameStatic, PrintEntry, SeatIdentity};
pub use log::{
    ClockAnswer, LOG_TAIL_CAP, LogAbility, LogEntry, LogEvent, LogFrom, LogObject, LogPlace,
    LogReveal, LogTail, LogTarget, LogZone, PolicyAct, PolicyAnswer,
};
pub use objects::{
    AbilitySource, BoardMana, CardIdentity, DamageSourceView, GrantSource, GrantedMana, HandObject,
    NamedFace, ObjectSummaryKey, OrderedTrigger, PermanentMark, PermanentMarks, PublicObject,
    RulesFace, StackItem, StackText, TokenAbility,
};
pub use patch::{
    ListEdit, PatchError, ViewDigest, ViewField, ViewFrame, ViewLost, ViewPatch, ViewReader,
    ViewSender, Zone, ZoneEdit, apply, diff, digest,
};
pub use player_view::{
    Ballot, ChosenAction, Division, HeldChoice, LostSeat, PlayerControl, PlayerView, SeatClock,
    TargetingContext, WordChange,
};
pub use seats::{CommanderDamage, CommanderView, HouseAnswer, LossCause, ManaPoolView, SeatView};
pub use seen::{Seen, SeenIn};
pub use shared_name::SharedName;
pub use shown_hands::{SeatSetting, SharedHand};
pub use spectator::SpectatorView;
mod table;
pub use statics_stream::{MorePrints, StaticFrame, StaticLost, StaticReader, StaticSender};
pub use status::ObjectStatus;
pub use table::{ArchenemyTable, EmperorTable, TableFacts, TeamTable};
pub use turn::{DayNight, Phase, Step};

/// Protocol version of the view payload. Bumped on any breaking change so a
/// client can refuse a host it cannot render rather than mis-rendering it.
///
/// 26 added [`GameStatic::decision_secs`] and [`GameStatic::reconnect_secs`]
/// (#98) — the two limits the table plays at. Since #85 a room picks its own
/// clock, so both are per table, and a client was told neither.
///
/// They are on this payload rather than on a view because they are known at
/// join and constant for the game, and because the reconnect window is the
/// one number a client cannot be sent when it needs it: it is disconnected
/// for exactly the window it would be counting. Three ways into a game have
/// no lobby row to read them from at all — `dev-table`, a rematch, and
/// taking over an AI chair — which is why the lobby listing is not enough.
///
/// 25 added [`PlayerView::decision_remaining_ms`] (#68). The decision clock
/// has run since the engine moved into a process of its own and reached no
/// seat at all, so a player saw nothing for ten minutes and then lost a
/// decision in silence. Nothing else moved: the number is computed by
/// whoever owns the wall clock and handed in, because the host that builds
/// this view is forbidden one.
///
/// 24 added [`PlayerView::owed`] (#92): what the seat named by
/// [`PlayerView::awaiting`] still has to pay, when the engine has opened a
/// CR 605.3a mana window for it. The window is an ordinary priority round by
/// design, which is what made it invisible — a seat that had just agreed to
/// pay ward's tax was handed priority over two untapped Plains with nothing
/// castable and no stated reason to tap them, and passed.
///
/// 23 renamed `PlayerView::priority` to [`PlayerView::awaiting`] and fed it
/// from the pending question rather than from priority, and deleted
/// `is_my_priority`, which had no caller in the tree (#90). The three readers
/// of the old field all already meant "who are we waiting for", so the rename
/// is what makes them right — no logic moved with it.
///
/// 22 widened [`SubtypeSet`] from 512 bits to 1024 (#43). The widening is the
/// half this constant can defend: the array on the wire grows from eight
/// numbers to sixteen, and a client reading the old shape is turned away.
/// What it cannot defend is the other half of that ticket — a *renumbered*
/// table leaves the struct exactly as it was, so two builds agree on the shape
/// and disagree on what a number means. That is why subtype ids became
/// append-only in the same commit rather than trusting this number to carry
/// it.
/// 27 adds cosmetic holographic, glitter and galaxy print finishes.
/// 28 adds [`PublicObject::rules`] and `StackItem::Ability::rules`, the card
/// an object's abilities are printed on — the copied card's for a copy — and
/// makes `StackItem::Ability::text` an index into *that* card's sentences.
/// 29 replaces `SeatView::has_lost` with [`SeatView::loss`], which says why
/// (the bool is now the method [`SeatView::has_lost`]), and adds
/// [`SeatView::house_answered`], so a game lost while the house was answering
/// for a seat is not drawn as one the player played and lost (#83).
/// 30 adds [`PublicObject::flashback`], what the viewing seat may pay to cast
/// a card from its graveyard: the engine lists that cast only once its price
/// is floating, so a planner that could not see it never tapped for it
/// (#242).
/// 31 adds [`PublicObject::grants`], who granted each granted ability and in
/// which sentence, so a client draws the grantor's text on that row (#212).
/// 32 adds [`PlayerView::deciding`], the seats still deciding their opening
/// mulligan, which every seat now answers at once (#257). While it is not
/// empty, [`PlayerView::awaiting`] is per seat: this seat while it has a
/// question open, `None` once it has kept. So a seat that has kept is told no
/// remainder.
/// 33 adds the game log (#262): [`LogTail`] and what it carries. It is not a
/// field of [`PlayerView`], which stays a snapshot; it travels beside the
/// view in the same envelope, and an agent answering from a view never sees
/// it.
/// 34 adds teammates' hands shown on request (#265):
/// [`PlayerView::shared_hands`] and the three sets beside it, and
/// [`SeatSetting`], what a seat sends to show, withdraw, ask or decline.
/// 35 adds [`PlayerView::policy_acts`], what this seat's own per-ability
/// policies answered for it since it last answered by hand (#234).
/// 36 makes the game log read like a chat (#300): [`LogEntry::at`], when
/// the host wrote a line; where a land was played or a spell cast from
/// ([`LogFrom`]); where in a library a card went ([`LogPlace`]); and which
/// registry token a line names.
/// 37: face-up log events and authoritative targeting context.
/// 38 adds the public creature type named for a permanent.
/// 39 adds the public suspend state of exiled cards.
/// 40 adds explicitly revealed library tops, never library contents.
/// 41 adds [`PublicObject::chosen_name`], the card name chosen for a
/// permanent as it entered (Pithing Needle), as the card and face it names.
/// 42 adds [`PublicObject::unlocked_doors`], which halves of a Room are
/// unlocked (CR 709.5c).
/// 43 writes every mana cost in a view ([`PublicObject::flashback`],
/// [`PlayerView::owed`]) as its notation, `"{2}{U}{U}"`, and no longer as
/// the sixteen-slot list a replicated cost overflowed.
/// 44 adds the attacking bands (CR 702.22c): [`CombatView::bands`], and
/// the log line an attacker joining a band writes, [`LogEvent::Banded`].
/// Compatible addition: `SeatView::no_max_hand_size` defaults to false when
/// absent; older readers ignore the additional JSON field.
/// Compatible addition: the public chosen opponent defaults to absent.
/// Version 45 adds public permanent choices (`LogEvent::CardsKept`).
/// Compatible addition: [`ManaPoolView::spending`] defaults to exact colors;
/// older readers ignore this extra field and retain their conservative
/// planning. Existing mana counts, enum variants and field types are unchanged.
/// Version 46 widens the [`LogEvent::Damage`] amount from `u16` to `u32` so
/// large paid X values retain their full damage amount in public logs.
/// Version 47 distinguishes fixed mana debts from optional payments of any
/// amount in [`PlayerView::owed`].
/// Version 48 accompanies explicit damage replacement ordering and
/// simultaneous prevention allocation decisions in the choice protocol.
/// Version 49 adds exact, entitled descriptions of damage-source incarnations.
/// Version 50 makes stack and retarget targets versioned and adds historical
/// target descriptions in `PlayerView::target_objects`.
/// Version 51 adds finite damage redirection to the damage-effect choices.
/// Version 52 accompanies temporary special-action offers and answers.
/// Version 53 distinguishes the answering actor from the resource player,
/// projects hands inspected through control, and widens mana counters.
/// Version 54 leaves a [`PublicObject`]'s fields out of the JSON while they
/// are at their default (`None`, empty, `false`, zero) and reads a missing
/// one as that default (`wire.rs`): a reader of 53 requires some of them.
/// Version 55 adds the game log's [`LogEvent::BecameMonarch`], a variant a
/// reader of 54 cannot parse.
/// Compatible addition: [`PlayerView::casting`], the card this seat may take
/// back with `PlayerAction::CancelCast`, absent when `None`; a reader of 55
/// without it ignores it.
/// Compatible addition: [`PlayerView::clocks`], every seat's running
/// decision clock (owner, 08.10.2026), absent while empty; a reader of 55
/// without it ignores it.
/// Version 56 adds the game log's [`LogEvent::ConnectionLost`] (a player's
/// connection is gone: the table waits, or is paused), a variant a reader
/// of 55 cannot parse.
/// Compatible addition: [`PlayerView::lost`], every player whose connection
/// is lost and how long the table still waits for them, absent while empty;
/// a reader of 56 without it ignores it.
/// Version 57 adds the game log's [`LogEvent::CoinFlipped`] (CR 705), a
/// variant a reader of 56 cannot parse.
///
/// Version 58 adds resolution color combinations to the engine's choice enum;
/// older clients cannot decode that choice. Public hand reveals add defaulted
/// fields to the player/spectator views and preserve their disclosure origin.
/// Compatible addition: [`PublicObject::prepared_spell`] identifies the frozen
/// exiled prepare spell; older readers ignore the defaulted optional field.
/// Version 59 adds the distinct saddle-cost prompt to the engine choice enum.
///
/// [`SubtypeSet`]: baylee_core::types::SubtypeSet
/// Version 60 adds flying, shadow, indestructible and hone counter kinds.
/// Version 61 identifies divided-damage recipients as exact objects or players.
/// Version 62 adds an explicit reveal choice for competing discard replacements.
/// Version 63 adds energy-payment/proliferate prompts, radiation totals and
/// the public log's player-counter changes.
/// Version 64 adds counter-kind choices and widens indexed options to u32.
/// Version 65 adds stun counters and variable energy/counter-recipient choices.
/// Version 66 adds the optional tapped-entry/player-counter prompt.
/// Version 67 adds variable activation limits and the amass Army choice.
/// Version 68 adds entry-sacrifice acceptance and numeric sacrifice choices.
/// Version 69 adds choices between simultaneous and competing entry replacements.
/// Version 70 distinguishes private library inspection from hand inspection.
/// Version 71 adds behold and numeric choices, and type-restricted card naming.
/// Version 72 adds finality counters and the casting choices in package 45.
/// Version 73 carries stable granted-ability identities, complete inherited
/// definitions and creature-activation mana permissions from package 46.
/// Readers must preserve sparse grant slots rather than infer list positions.
/// Version 74 adds the choice between standing and one-shot regeneration.
/// Version 75 widens explicit life payment amounts to preserve costs above 65535.
/// Version 76 adds bore counters and exact-or-none optional tap payments.
/// Version 77 adds the log's phase per line, whether an ability line's
/// ability was activated or triggered, its `Aimed` line (the modes and
/// targets a spell or an ability on the stack was announced with), and the
/// `ObjectStatus::NO_ABILITIES` bit.
/// Version 78 adds public speed totals to each seat.
/// Version 79 adds shield counters, damage amount replacement/reflection
/// choices, and shield/additional-counter replacement prompts. Older readers
/// cannot decode these new counter and imported engine choice variants.
/// Version 80 adds the imported damage-clearing destruction replacement prompt.
/// Version 81 adds battle defenders and defense counters. The defaulted
/// optional battle protector field is an additive public designation.
/// Version 82 adds mutate/dungeon resolution choices and separates token status
/// from the image identifier used for a physical melded permanent.
/// Version 83 tells votes (CR 701.38a): the engine choice's `ChoicePrompt::Vote`
/// and the game log's [`LogEvent::Voted`], variants a reader of 82 cannot
/// parse. Compatible addition beside them: [`PlayerView::ballots`] and
/// [`SpectatorView::ballots`], the vote in progress, absent while empty.
/// Version 84 asks Liar's Pendulum's guess as its own engine prompt,
/// `YesNoPrompt::GuessNamedCardInHand`, naming whose hand and the card whose
/// name was chosen aloud: a variant a reader of 83 cannot parse.
/// Version 85 asks buyback (CR 702.27a) and multikicker (CR 702.33c) as engine
/// prompts, `YesNoPrompt::Buyback` and `NumberPrompt::Multikicker`, and where a
/// resolved spell goes when more than one "instead" wants it (CR 616.1e),
/// `CastModeKind::SpellEnding`: variants a reader of 84 cannot parse.
/// Compatible additions beside them:
/// [`PublicObject::times_kicked`] and [`PublicObject::bought_back`], absent
/// on anything that is no spell so announced.
/// Version 86 asks the order of triggered abilities going on the stack at once
/// (CR 603.3b): `ArrangePrompt::TriggerOrder` and `ArrangePlace::Stack`, engine
/// variants a reader of 85 cannot parse, whose handles are explained by
/// [`PlayerView::trigger_order`], additive and absent while empty.
/// Version 89 writes the rest of a game's frames in binary: `GameStatic`, the
/// log, the question and a seat's settings.
/// Version 88 writes a `ViewFrame` in binary (`baylee_core::wire`).
/// Version 87 sends a view as a `ViewFrame`: whole once, then as what changed
/// (`docs/protocol/views.md` §"Views as patches (view 90, protocol 42)"), and a spectator
/// the public view as a `PlayerView` on the same stream.
/// Version 90 asks whether to cast a discarded card for its madness cost and
/// labels that alternative-cost route: `YesNoPrompt::Madness` and
/// `CastModeKind::Madness`, engine variants a reader of 89 cannot parse.
/// Compatible additions beside them: [`PublicObject::chosen_color`] and
/// [`PublicObject::chosen_x`], absent when `None`.
/// Version 91 adds the library-top alternative cost paid with life equal to
/// the spell's mana value, and lets an entitled seat see its own library top
/// privately. Older readers cannot decode the new cast-mode variant.
/// Version 92 adds `ChoicePrompt::SearchLibraryTappedAndHand` (Kodama's Reach,
/// Cultivate) and `YesNoPrompt::RevealHandForGuess` (Liar's Pendulum), engine
/// prompt variants an older reader cannot decode. Compatible addition beside
/// them: [`LogEvent::DidNotResolve::ability`], absent when `false`.
/// Version 93 tells held APNAP choices (CR 101.4b, CR 101.4d): the game log's
/// [`LogEvent::CardsChosen`] with [`ChosenAction`], a variant a reader of 92
/// cannot parse. Compatible additions beside it: [`PlayerView::held_choices`]
/// and [`SpectatorView::held_choices`] (absent while empty), plus
/// [`PublicObject::second_chosen_subtype`], [`PublicObject::chosen_card_type`],
/// [`PublicObject::chosen_number`] and [`PublicObject::linked_exile`], absent
/// when unset or empty.
/// Version 94 adds `YesNoPrompt::KickerOption` for multi-kicker spells
/// (CR 702.33b, CR 702.33f), an engine prompt variant a reader of 93 cannot
/// decode.
/// Version 95 adds `ChoicePrompt::Amplify` for Amplify hand reveals
/// (CR 702.38a, CR 702.38b), an engine prompt variant a reader of 94 cannot
/// decode.
/// Version 96 adds `CastModeKind::Bestow` (CR 702.103) and
/// `CastModeKind::JumpStart` (CR 702.133a), engine cast-mode variants a reader
/// of 95 cannot decode.
/// Version 97 adds `CastModeKind::Blitz` (CR 702.152a), an engine cast-mode
/// variant a reader of 96 cannot decode.
/// Version 98 adds `CastModeKind::Emerge` (CR 702.119), `YesNoPrompt::Bargain`
/// (CR 702.166), and `LegalActions::spell_spending` (CR 609.4b).
/// Version 99 adds `CastModeKind::Fused` (CR 702.102), `NumberPrompt::Squad`
/// (CR 702.157), `YesNoPrompt::Offspring` (CR 702.175), and
/// `ChoicePrompt::ManifestDread` (CR 701.62).
/// Version 100 adds `CastModeKind::Plot` and [`PublicObject::plotted`]
/// (CR 702.170) alongside `YesNoPrompt::Casualty` (CR 702.153).
/// Version 101 adds `CastModeKind::Impending` (CR 702.176) and
/// `YesNoPrompt::Gift` (CR 702.174), engine variants a reader of 100 cannot
/// decode.
/// Version 102 adds `CastModeKind::Warp` and [`PublicObject::warped`]
/// (CR 702.185), `ChoicePrompt::Devour` (CR 702.82), and [`ManaPoolView::snow`]
/// (CR 107.4h).
/// Version 103 adds `CastModeKind::Retrace` (CR 702.81a),
/// `YesNoPrompt::{Riot, Unleash}` (CR 702.136, CR 702.98), and
/// [`PublicObject::suspected`] (CR 701.60).
/// Version 104–107 unify Engine Waves 9a–10b (`YesNoPrompt::AssignDamageAsThoughUnblocked`,
/// `YesNoPrompt::ClashBottom`, `ChoicePrompt::ChooseRingBearer`,
/// `YesNoPrompt::{ChooseFirstCostBranch, OpeningHandBattlefield, OpeningHandReveal}`,
/// `CastModeKind::Sneak`, `YesNoPrompt::Endure`, `CastModeKind::Awaken`,
/// `ChoicePrompt::{Splice, CipherEncode, Champion}`, and
/// `YesNoPrompt::{Conspire, Tribute}`).
/// Version 108 makes the Class level designation public (CR 717) on
/// [`PublicObject`] and records its changes as [`LogEvent::ClassLevel`].
/// Version 109 adds named-option voting (`CastModeKind::VoteOption`,
/// `YesNoPrompt::AdditionalVote`, [`LogEvent::VotedOption`]; CR 701.38) and
/// `ChoicePrompt::CostRemoveCounter`.
/// Version 110 adds the initiative designation ([`PlayerView::initiative`],
/// [`SpectatorView::initiative`], [`LogEvent::TookInitiative`], CR 725) and
/// [`baylee_core::dungeon::Dungeon::Undercity`] (CR 309.4c).
/// Version 111 adds repeating modal choices (`CastModeKind::RepeatedModes`,
/// CR 700.2d) and divided counter distribution (`NumberPrompt::DivideCounters`,
/// CR 601.2d).
/// Version 112 adds non-kicker optional additional spell costs
/// (`CastModeKind::OptionalCost`, CR 118.8; `ChoicePrompt::CollectEvidence`,
/// CR 701.59; `ChoicePrompt::BeholdOrPay`, CR 701.60) and counter-kind choices
/// (`Pending::ChooseCounterKind`,
/// `PlayerAction::ChooseCounterKind`, and the remaining CR 122.1b keyword
/// counters on [`CounterKind`]). `YesNoPrompt::SearchLibrary` asks
/// whether to inspect and then shuffle the library.
/// `ChoicePrompt::SearchLibraryOrGraveyard` offers both zones after acceptance.
/// Bounded generic mana payments use `ManaPayment::Variable` during mana
/// generation. `NumberPrompt` has bounded payment amounts for mana, energy
/// and life.
/// Version 113 adds excluded printed supertypes to card-name choices.
/// Frozen workers may send the first version-113 mana layout. A seat reader
/// recognises it on the initial snapshot and follows that layout for its patches.
/// Version 114 adds `ManaPoolView::until_end_of_combat` so combat-scoped mana
/// (such as firebending, CR 702.189a) is distinguished from turn-scoped mana.
/// Version 115 adds [`PublicObject::does_not_untap`] (CR 502.3), which the
/// frozen version-113 layout leaves out and reads as `false`.
/// Version 116 adds `ManaPoolView::colorless_first`: the engine spends that
/// pool's colorless mana on a generic cost first
/// (`HouseRules::colorless_pays_generic_first`). The frozen version-113
/// layout leaves it out and reads it as `false`. Before any release shipped
/// 116 it also took `YesNoPrompt::RevealForMiracle`, an imported engine
/// prompt appended for the miracle reveal at the draw (CR 702.94a, rules
/// revision 1), which a client must answer; a frozen version-113 worker
/// plays revision 0 and never asks it.
/// Version 117 adds the other active player for shared team turns. Frozen
/// version-113 games always take individual turns.
/// Version 118 adds [`SeatView::experience`], [`SeatView::named_counters`],
/// [`SeatView::ring_temptations`], [`SeatView::ring_bearer`] (CR 701.54),
/// [`SeatView::dungeons_completed`] (CR 309.7), [`LogEvent::RingTempted`] and
/// [`PublicObject::marks`]. The frozen version-113 layout leaves the fields out
/// and reads them as zero and none; no worker that sends it writes the line.
/// Before any release shipped 118 it also came to mean that
/// [`PlayerView::looking_at`] holds, while its player has priority, the cards
/// from outside the game they may play (The Holodeck): an offer, where a reader
/// of 116, the last version released before, opens a sheet for cards revealed.
/// No such reader takes a table of 118, and the engines of the frozen
/// version-113 layout never fill the field then.
/// Version 119 adds [`LogEvent::PlanarDieRolled`] and [`LogEvent::Planeswalked`]
/// (CR 901), which only a table with Planechase writes, and the engine's
/// `GrantedActionKind::RollPlanarDie` among a seat's offers. No field is new:
/// the plane is an object in its controller's command zone. No worker that
/// sends the frozen version-113 layout plays such a table.
///
/// 120 adds the specialized table snapshot, two patch fields, the private
/// reveal offer and the public deal at game end (`TableFacts::final_traitor`).
/// Ordinary frames keep their previous bytes. The appended prompts
/// `YesNoPrompt::Exert` and `YesNoPrompt::SearchAndShuffle` are used from
/// rules revision 9.
///
/// 121 distinguishes the expiring action after a forced reveal, carries the
/// public division and hand sharing permissions of hidden teams, and adds the
/// Emperor payload and loss cause. The game type selects which of them the
/// table snapshot holds.
/// It also adds the public face-down deck count to the binary
/// [`LogEvent::Planeswalked`] line, which carries no card identities.
///
/// 122 carries the Archenemy chair, members of the active team and combat
/// declarers. Only the Archenemy payload uses the new layout.
/// It also adds [`ChosenAction::ChangeControl`] for a permanent chosen for a
/// simultaneous change of control from rules revision 9.
pub const VIEW_VERSION: u32 = 122;

// ------------------------------------------------------------------- targets

/// Exact target identities shared with engine choices.
pub use baylee_core::ids::TargetRef;

#[cfg(test)]
mod tests;
