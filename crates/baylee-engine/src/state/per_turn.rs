//! What a turn remembers: the per-turn tallies and records, play permissions, and the previous turn.

use crate::object::CounterKind;
use baylee_core::ids::{ObjectId, PlayerId};
use std::hash::Hash;

/// A `Vec<T>` on [`PerTurn`] that writes nothing into [`Hash`] while empty so
/// historical snapshots that do not populate the field keep their exact digest,
/// while any populated entry moves [`crate::state::GameState::snapshot_hash`].
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct PerTurnVec<T>(pub Vec<T>);

impl<T> Default for PerTurnVec<T> {
    fn default() -> Self {
        Self(Vec::new())
    }
}

impl<T> std::ops::Deref for PerTurnVec<T> {
    type Target = [T];
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<T: Hash> Hash for PerTurnVec<T> {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        if !self.0.is_empty() {
            self.0.as_slice().hash(state);
        }
    }
}

/// A `bool` on [`PerTurn`] that writes nothing into [`Hash`] while `false`.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub struct PerTurnBool(pub bool);

impl Hash for PerTurnBool {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        if self.0 {
            true.hash(state);
        }
    }
}

/// A `u32` counter on [`PerTurn`] that writes nothing into [`Hash`] while `0`.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub struct PerTurnCount(pub u32);

impl Hash for PerTurnCount {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        if self.0 > 0 {
            self.0.hash(state);
        }
    }
}

/// Per-turn list whose entries are always recorded in memory, and included in
/// [`Hash`] whenever `tracked` is set for the game and `items` is non-empty.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct PerTurnTracked<T> {
    /// Whether any card or ability in this game reads this history.
    pub tracked: bool,
    /// Entries recorded during the current turn.
    pub items: Vec<T>,
}

impl<T> Default for PerTurnTracked<T> {
    fn default() -> Self {
        Self {
            tracked: false,
            items: Vec::new(),
        }
    }
}

impl<T: Hash> Hash for PerTurnTracked<T> {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        if self.tracked && !self.items.is_empty() {
            self.items.as_slice().hash(state);
        }
    }
}

/// [`PerTurnTracked`] whose entries go into [`Hash`] behind the hash tag
/// `TAG`, so that no other list with the same entries hashes alike.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct PerTurnTagged<T, const TAG: u16>(pub PerTurnTracked<T>);

impl<T, const TAG: u16> Default for PerTurnTagged<T, TAG> {
    fn default() -> Self {
        Self(PerTurnTracked::default())
    }
}

impl<T: Hash, const TAG: u16> Hash for PerTurnTagged<T, TAG> {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        if self.0.tracked && !self.0.items.is_empty() {
            255_u8.hash(state);
            TAG.hash(state);
            self.0.items.as_slice().hash(state);
        }
    }
}

/// A static game-wide tracking flag on [`PerTurn`] that contributes nothing to
/// `PerTurn::hash` (so games without any reader keep their exact state hash).
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub struct PerTurnTrackedFlag(pub bool);

impl Hash for PerTurnTrackedFlag {
    fn hash<H: std::hash::Hasher>(&self, _state: &mut H) {}
}

/// Per-turn chosen-mode bitmasks (`Effect::ChooseOneRestricted` with
/// `ModalRestriction::OncePerTurn`, CR 700.2i), keyed by `(incarnation, ability_index)`.
/// Writes nothing into [`Hash`] while empty so existing snapshot hashes are preserved;
/// tags populated maps with disjoint hash tag `361_u16`.
/// Per-turn `(attacker_player, attacked_player)` records for
/// `Condition::PlayerAttackedYouThisTurn`. Emits zero bytes into [`Hash`]
/// while untracked or empty; tags populated tracked entries with `555_u16`.
#[derive(Clone, Default, PartialEq, Eq, Debug)]
pub struct PerTurnAttackedPlayers {
    /// Whether any card in this game reads `Condition::PlayerAttackedYouThisTurn`.
    pub tracked: bool,
    /// Distinct `(attacking_player, attacked_player)` pairs declared this turn.
    pub items: Vec<(PlayerId, PlayerId)>,
}

impl Hash for PerTurnAttackedPlayers {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        if self.tracked && !self.items.is_empty() {
            255_u8.hash(state);
            555_u16.hash(state);
            1_u8.hash(state);
            self.items.as_slice().hash(state);
        }
    }
}

/// Combat phases begun this turn (CR 506.1, CR 500.8), for
/// `Condition::FirstCombatPhaseOfTurn`. Counted in every game, but written
/// into [`Hash`] only while a card in the game reads it and a combat has
/// begun, tagged `615_u16`: a game without such a card keeps every hash it
/// recorded before the count existed.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct PerTurnCombatPhases {
    /// Whether any card in this game reads `Condition::FirstCombatPhaseOfTurn`.
    pub tracked: bool,
    /// Combat phases begun this turn (a skipped one never begins).
    pub begun: u32,
}

impl Hash for PerTurnCombatPhases {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        if self.tracked && self.begun > 0 {
            255_u8.hash(state);
            615_u16.hash(state);
            self.begun.hash(state);
        }
    }
}

#[derive(Clone, Default, PartialEq, Eq, Debug)]
pub struct PerTurnModalMasks(
    pub std::collections::BTreeMap<(baylee_core::ids::DamageSourceRef, u32), u64>,
);

impl Hash for PerTurnModalMasks {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        if !self.0.is_empty() {
            255_u8.hash(state);
            361_u16.hash(state);
            self.0.hash(state);
        }
    }
}

/// Seats that have already performed or replaced a non-(first-in-draw-step)
/// draw this turn (`ReplacementRule::ReplaceDrawWithDrawsThen { first_extra_this_turn: true }`;
/// *Reed Richards, Smartest Man*). Emits reserved hash tag `581` only when
/// tracked and non-empty so unrelated games keep identical replay hashes.
#[derive(Clone, Default, PartialEq, Eq, Debug)]
pub struct PerTurnExtraDraws {
    /// Whether any card in this game reads first-extra-draw history.
    pub tracked: bool,
    /// Seats that already had an extra draw this turn.
    pub seats: Vec<PlayerId>,
}

impl PerTurnExtraDraws {
    /// Record an extra draw for `player` (idempotent, canonical sorted order).
    pub fn mark(&mut self, player: PlayerId) {
        if let Err(pos) = self.seats.binary_search(&player) {
            self.seats.insert(pos, player);
        }
    }

    /// Whether `player` already had an extra draw this turn.
    #[must_use]
    pub fn has(&self, player: PlayerId) -> bool {
        self.seats.contains(&player)
    }
}

impl Hash for PerTurnExtraDraws {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        if self.tracked && !self.seats.is_empty() {
            let mut seats = self.seats.clone();
            seats.sort_unstable();
            255_u8.hash(state);
            581_u16.hash(state);
            seats.as_slice().hash(state);
        }
    }
}

/// Pair-specific blocking requirement ("`blocker` blocks `attacker` this
/// combat / this turn if able", CR 509.1c, CR 702.39a).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MustBlockRequirement {
    /// Exact creature incarnation required to block.
    pub blocker: baylee_core::ids::DamageSourceRef,
    /// Exact creature incarnation that must be blocked if able.
    pub attacker: baylee_core::ids::DamageSourceRef,
    /// Expires at end of combat (`true`, e.g. Provoke) or at cleanup (`false`).
    pub this_combat_only: bool,
}

/// Only a shared turn has a second set of these per-player facts.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub struct OtherHead {
    /// Lands that were untapped before this team's untap step.
    pub untapped_lands_at_start: u32,
    /// Hand size before this team's untap step.
    pub hand_size_at_start: u32,
    /// The second head already made their first draw of this draw step.
    pub drew_in_draw_step: bool,
    /// During a step ability, the player referred to by "that player"
    /// (CR 805.4d). Restored before a resolution suspends.
    pub(crate) step_subject: Option<PlayerId>,
}

impl Hash for OtherHead {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        // Games with individual turns must keep their exact snapshot bytes.
        if *self != Self::default() {
            805_u16.hash(state);
            self.untapped_lands_at_start.hash(state);
            self.hand_size_at_start.hash(state);
            self.drew_in_draw_step.hash(state);
            self.step_subject.hash(state);
        }
    }
}

/// Per-turn counters for conditional triggers (reset at every turn start).
#[derive(Clone, Hash, Debug)]
#[allow(clippy::struct_excessive_bools)]
pub struct PerTurn {
    /// Untapped lands controlled by this turn's active player at its start,
    /// before untapping or phasing; independent of any source's presence.
    pub untapped_lands_at_start: u32,
    /// Cards in the active player's hand at this turn's boundary.
    pub hand_size_at_start: u32,
    /// The other active player's independent snapshots in Two-Headed Giant.
    pub other_head: OtherHead,
    /// Main phases actually begun this turn; the first need not be precombat.
    pub main_phases_begun: u32,
    /// A permanent card actually arrived in each owner’s graveyard this turn.
    pub descended: Vec<bool>,
    /// Whether the inherent speed ability has triggered for each seat this turn.
    pub speed_triggered: Vec<bool>,
    /// Actual sacrifices, counted once per projected subtype and sacrificing seat.
    pub sacrificed_subtypes:
        std::collections::BTreeMap<(PlayerId, baylee_core::ids::SubtypeId), u32>,
    /// Whether a permanent left under each player's control this turn.
    pub revolt: Vec<bool>,
    /// Whether each player put a nontoken permanent onto the battlefield
    /// this turn (Arboria): the player who put it there, not the one it
    /// entered under (the card's 2022-12-08 ruling). That is the putter of
    /// the event (`entry::Entries::putter`: the controller of the resolving
    /// spell or ability, the player playing a land), and the player it
    /// entered under where no event names one.
    pub put_nontoken_permanent: Vec<bool>,
    /// Whether each player's next spell this turn has improvise (Archway of
    /// Innovation, `Effect::NextSpellThisTurnHasImprovise`); spent by that
    /// player's next cast.
    pub improvise_next_spell: Vec<bool>,
    /// Additive generic reduction for each player's next spell this turn.
    /// Multiple grants add together; the next successful cast spends the total.
    pub next_spell_cost_reduction: Vec<u32>,
    /// Whether each player cast an instant or sorcery this turn.
    pub instant_or_sorcery_cast: Vec<bool>,
    /// Source incarnations and players they actually damaged this turn.
    pub player_damage: std::collections::BTreeSet<(baylee_core::ids::DamageSourceRef, PlayerId)>,
    /// Noncreature spells cast this turn, per player.
    pub noncreature_spells: Vec<u32>,
    /// Cards drawn this turn, per player.
    pub draws: Vec<u32>,
    /// Whether the active player has drawn a card in this turn's draw step.
    /// For shared turns this is the captain's flag. The other player has
    /// an independent flag in `other_head`. A draw in upkeep sets neither.
    pub drew_in_draw_step: bool,
    /// All spells cast this turn, per player (second-spell triggers).
    pub spells_cast: Vec<u32>,
    /// Completed instant casts per player, independent of spell resolution.
    pub instants_cast: Vec<u32>,
    /// Union of subtypes controlled at actual entry during this turn.
    pub entered_subtypes: Vec<baylee_core::types::SubtypeSet>,
    /// Creature arrivals under each player's control, including later departures.
    pub creatures_entered: Vec<u32>,
    /// Arrivals awaiting the complete simultaneous battlefield projection.
    pub(crate) pending_entry_history: Vec<baylee_core::ids::DamageSourceRef>,
    /// Exact graveyard successors of actual discards, paired with their discarder.
    pub discarded_to_graveyard: Vec<(baylee_core::ids::DamageSourceRef, PlayerId)>,
    /// Players who may cast no further spells this turn (Conduit of
    /// Worlds: "If you do, you can't cast additional spells this turn").
    /// Read by `casting::may_begin_casting`, written by the cast that
    /// set it.
    pub no_more_spells: Vec<bool>,
    /// Whether each player lost life this turn (Luminarch Ascension).
    /// Written by [`GameState::change_life`] and nothing else.
    pub life_lost: Vec<bool>,
    /// Cumulative loss, independent of later life gains, for counted costs.
    pub life_lost_amount: Vec<u32>,
    /// Seats that lost life in the most recent completed turn.
    pub life_lost_last_turn: PerTurnTracked<PlayerId>,
    /// Cumulative life actually gained this turn; later losses do not subtract.
    pub life_gained_amount: Vec<u32>,
    /// The damage dealt to each player this turn, per seat ("the damage
    /// dealt to you this turn", Simulacrum). Written by
    /// [`GameState::damage_player`] and nothing else.
    pub damage_dealt_to: Vec<u32>,
    /// Actual positive permanent damage, deduplicated by both incarnations.
    /// This historical fact survives cleanup; reset only as the turn ends.
    pub(crate) permanent_damage: Vec<crate::damage_history::DamageRecord>,
    /// Exact source and graveyard successor for creatures that died after damage.
    pub(crate) damaged_creature_deaths: Vec<crate::damage_history::DamagedCreatureDeath>,
    /// Creatures that died this turn, all players (Emeritus of Woe's
    /// re-prepare condition).
    pub creatures_died: u32,
    /// Positive counter placements, keyed by exact recipient and kind.
    pub counter_placements:
        std::collections::BTreeSet<(baylee_core::ids::DamageSourceRef, CounterKind)>,
    /// What entered the battlefield this turn, in arrival order
    /// (`Filter::EnteredThisTurn`). Written where a `ZoneChanged` into the
    /// battlefield is journaled: [`GameState::move_object`] and a token's
    /// arrival.
    pub entered_battlefield: Vec<ObjectId>,
    /// Every card drawn this turn, as the object it became in its drawer's
    /// hand: the id and the version it arrived with. Sylvan Library's
    /// "cards in your hand drawn this turn" reads it; an entry whose version
    /// no longer matches the object's is a card that has left the hand since
    /// (CR 400.7) and is no longer one of them. Written by
    /// [`GameState::draw_cards`] and nothing else.
    pub drawn: Vec<(ObjectId, u32)>,
    /// Draws performed by the original instruction, excluding replacement draws (CR 614.11b).
    pub instruction_drawn: Vec<(ObjectId, u32)>,
    /// How many times each ability of each object has resolved this turn
    /// (Nissa, Resurgent Animist's "the second time this ability has
    /// resolved this turn"). Written by the stack's resolution of an
    /// ability and nothing else; see [`AbilityResolved`].
    pub resolved: Vec<AbilityResolved>,
    /// What each Muldrotha-style allowance has let its controller play from
    /// the graveyard this turn ([`GraveyardPlay`]).
    pub graveyard_plays: Vec<GraveyardPlay>,
    /// Successful casts under a particular once-per-turn graveyard allowance.
    pub graveyard_allowances_used: Vec<(PlayerId, baylee_core::ids::EffectId)>,
    /// What was put into a graveyard this turn, from anywhere, in arrival
    /// order (`Filter::PutIntoGraveyardThisTurn`). Written by
    /// [`GameState::move_object`], beside `entered_battlefield`.
    pub entered_graveyard: Vec<ObjectId>,
    /// The objects that are exiled if they would die this turn, each with
    /// its version (`Effect::ExileIfDiesThisTurn`, CR 400.7): read by
    /// `replacement::graveyard_destination`.
    pub exile_if_dies: Vec<(ObjectId, u32)>,
    /// Camouflage resolved this turn: "instead of declaring blockers, each
    /// defending player … divides them into a number of piles" (read by
    /// `Engine::ask_blockers`).
    pub camouflage: bool,
    /// The permanents no regeneration shield is applied to this turn, each
    /// with its version (`Effect::CantBeRegeneratedThisTurn`, CR 701.19c):
    /// read by `sba::destroy`.
    pub cant_regenerate: Vec<(ObjectId, u32)>,
    /// The creatures declared as attackers this turn, each with its
    /// version (`Filter::AttackedThisTurn`, CR 508.1): written by
    /// `Engine::declare_attackers` and nothing else, so a creature put onto
    /// the battlefield attacking is not in it (CR 508.4).
    pub attacked: Vec<(ObjectId, u32, PlayerId)>,
    /// Every block this turn: blocker and attacker as the objects they were
    /// (CR 400.7), and who controlled the attacker as it became blocked
    /// (Glyph of Reincarnation's "the player who controlled that creature
    /// the last time it became blocked by that Wall"). Written by
    /// `GameState::declare_block` and nothing else.
    pub blocks: Vec<BlockRecord>,
    /// Every positive amount of damage dealt this turn, after prevention,
    /// with its source as it was when it dealt it (`Amount::DamageThisTurn`,
    /// `Filter::DealtDamageToSourceThisTurn`, Backdraft).
    pub damage_log: Vec<DamageLogEntry>,
    /// Creatures that could have attacked during this turn's declare attackers
    /// step (Season of the Witch).
    pub could_have_attacked: Vec<(ObjectId, u32)>,
    /// `(target_player, drawn_card)` pairs watched by Wand of Ith this turn.
    pub wand_of_ith_targets: Vec<(PlayerId, ObjectId)>,
    /// `(source, version)` pairs whose damage to creatures prevents them from
    /// regenerating this turn.
    pub damage_cant_regenerate_sources: Vec<(ObjectId, u32)>,
    /// `(source, version)` pairs whose damage to creatures causes them to be
    /// exiled instead if they die this turn.
    pub damage_exile_if_dies_sources: Vec<(ObjectId, u32)>,
    /// `(ability_source, tapped_object)` pairs recording permanents tapped this
    /// turn to pay an activation cost of `ability_source` (Vodalian War Machine).
    pub tapped_for_ability: Vec<(
        baylee_core::ids::DamageSourceRef,
        baylee_core::ids::DamageSourceRef,
    )>,
    /// Active player skips their draw step this turn (Fatespinner).
    pub skip_draw_step: bool,
    /// Active player skips their main phases this turn (Fatespinner).
    pub skip_main_phases: bool,
    /// Active player skips their combat phases this turn (Fatespinner).
    pub skip_combat_phases: bool,
    /// Pair-specific blocking requirements active for this combat or turn
    /// (Provoke, Rampant Elephant, Hunt Down; CR 509.1c, CR 702.39a).
    pub must_block_pairs: PerTurnVec<MustBlockRequirement>,
    /// Players who cast a spell for its warp cost this turn, one entry per
    /// warped spell (`CR 702.185c`: Void capability and warped-this-turn
    /// counts). Empty `PerTurnVec` preserves historical snapshot digests.
    pub spells_warped: PerTurnVec<PlayerId>,
    /// Players who committed a crime this turn (CR 700.13).
    pub crimes_committed: PerTurnTracked<PlayerId>,
    /// Cumulative mana spent to cast spells this turn per player (expend,
    /// CR 700.14).
    pub mana_expended_on_spells: PerTurnTracked<(PlayerId, u32)>,
    /// LIFO stack of remaining/created phases for the current turn when
    /// [`Effect::AdditionalCombatPhase`] has resolved (CR 500.8).
    pub extra_phases: PerTurnVec<crate::turn::Phase>,
    /// Whether [`Self::extra_phases`] governs phase exits for the rest of this turn.
    pub phase_stack_active: PerTurnBool,
    /// Number of additional combat phases created this turn (bounded to prevent
    /// nonterminating infinite phase creation).
    pub extra_phases_created: PerTurnCount,
    /// Cumulative cards cycled or discarded this turn per player
    /// ([`baylee_cards_dsl::SpellCastMetric::CardsDiscardedThisTurn`], CR 701.9a).
    pub cards_discarded: PerTurnTracked<(PlayerId, u32)>,
    /// Permanents sacrificed from the battlefield this turn, with frozen
    /// pre-departure snapshots for
    /// [`baylee_cards_dsl::SpellCastMetric::PermanentsSacrificedThisTurn`].
    pub sacrificed_permanents: PerTurnTracked<SacrificedPermanentRecord>,
    /// Per-incarnation chosen-mode bitmasks for `ModalRestriction::OncePerTurn`
    /// (`Effect::ChooseOneRestricted`, CR 700.2i), cleared at end of turn.
    pub modal_modes_this_turn: PerTurnModalMasks,
    /// Every zone change this turn with a frozen snapshot of the object as it
    /// was (`Amount::EnteredThisTurn`). Written only while some card in the
    /// game reads it (`tracked`), so a game without one keeps every digest.
    pub zone_changes: PerTurnTracked<ZoneChangeRecord>,
    /// Every spell cast this turn, frozen as it became cast
    /// (`Amount::SpellsCastMatchingThisTurn`,
    /// `Amount::DistinctCardTypesCastThisTurn`). Written only while tracked.
    pub spells_cast_log: PerTurnTracked<SpellCastRecord>,
    /// Who put which kind of counter on which exact incarnation this turn
    /// (`Condition::CountersPlacedOnSourceThisTurn { by_you: true, .. }`),
    /// each triple once. Hashed when tracked.
    pub counter_placers: PerTurnTracked<CounterPlacerRecord>,
    /// Positive counter placements, with the recipient's controller and type at placement.
    pub(crate) counter_placement_facts: PerTurnTracked<CounterPlacementFact>,
    /// Spells cast this turn, with frozen stack-time snapshots for
    /// [`baylee_cards_dsl::Modifier::FirstSpellEachTurnCostAdjust`].
    pub cast_spells_this_turn: PerTurnTracked<CastSpellRecord>,
    /// Whether any card in this game reads `ManaColorSpentToCast` or
    /// `ColorsOfManaSpentToCast` (so ordinary games skip attaching
    /// `Rider::ManaTypesSpent` and keep their exact snapshot digests).
    pub track_mana_types_spent: PerTurnTrackedFlag,
    /// Whether any card in this game reads `CastFromZone` / `SourceCastFromZone`
    /// for `Exile`, `Library`, or `Command` (`Rider::CastOriginZone`).
    pub track_cast_origin_zone: PerTurnTrackedFlag,
    /// Whether any card in this game reads `Filter::Emerged`
    /// (`Rider::Emerged`).
    pub track_emerged: PerTurnTrackedFlag,
    /// Whether any card in this game reads `Filter::HasDealtDamage`
    /// (`Rider::HasDealtDamage`).
    pub track_has_dealt_damage: PerTurnTrackedFlag,
    /// Whether any card in this game reads `Filter::ExiledByYou` or
    /// `AltCastZones::ExiledByYou` (`Rider::ExiledBy`).
    pub track_exilers: PerTurnTrackedFlag,
    /// Whether a card asks which other player spent mana on a spell
    /// (`PaidRecord::helped_by`).
    pub track_helpers: PerTurnTrackedFlag,
    /// Whether a card asks for base power or toughness, so projections keep
    /// them (`Characteristics::base_pt`).
    pub track_base_pt: PerTurnTrackedFlag,
    /// Graveyard card incarnations put there while surveilling this turn,
    /// paired with the surveilling player (`Filter::SurveilledByYouThisTurn`).
    pub surveilled_cards: PerTurnTracked<(baylee_core::ids::DamageSourceRef, PlayerId)>,
    /// Seats that have already surveilled one or more cards this turn
    /// (`Trigger::Surveilled { first_this_turn: true, .. }`).
    pub surveilled_seats: PerTurnTracked<PlayerId>,
    /// Per-player count of cards foretold via the foretell special action this
    /// turn (`Modifier::ForetellActionCostsLess { first_each_turn_only: true, .. }`).
    pub cards_foretold: PerTurnTracked<(PlayerId, u32)>,
    /// Chronological log of cards discarded this turn (with pre-discard hand
    /// snapshots) for `Trigger::OneOrMoreCardsDiscarded { first_this_turn: true, .. }`.
    pub discard_history: PerTurnTracked<DiscardHistoryRecord>,
    /// Seats that already had a non-(first-in-draw-step) draw this turn.
    pub extra_draw_occurred: PerTurnExtraDraws,
    /// `(attacking_player, attacked_player)` pairs declared this turn
    /// (`Condition::PlayerAttackedYouThisTurn`).
    pub attacked_players: PerTurnAttackedPlayers,
    /// Whether any card in this game reads `PlayerFilter::OpponentNotAttackedBySourceLastCombat`.
    pub track_last_combat_attacked: PerTurnTrackedFlag,
    /// Energy counters paid or lost per player this turn (`Amount::EnergyRemovedThisTurn`).
    pub energy_removed: PerTurnTracked<EnergyRemovedRecord>,
    /// Distinct `(attacker, defender)` pairs attacked directly this turn
    /// (`Amount::OpponentsAttackedThisTurn`).
    pub opponents_attacked: PerTurnTracked<OpponentAttackedRecord>,
    /// The total power of each declaration of attackers this turn, by the player
    /// whose creatures they were (`Trigger::FirstAttackWithTotalPower`).
    pub attack_powers: PerTurnTracked<(PlayerId, i32)>,
    /// Activated abilities activated this turn (`Modifier::FirstActivatedAbilityEachTurnCostLess`).
    pub activated_abilities_this_turn: PerTurnTracked<ActivatedAbilityRecord>,
    /// Who activated an ability of which keyword this turn, each pair once: the
    /// "first equip ability you activate each turn"
    /// (`StaticRule::AlternativeActivationCost`).
    pub keyword_activations: PerTurnTracked<KeywordActivated>,
    /// Permanents targeted by spells or abilities this turn (`Trigger::BecomesTargetEx` `first_time_each_turn`).
    pub targeted_this_turn: PerTurnTracked<TargetedRecord>,
    /// Permanents that have become tapped this turn
    /// (`Trigger::BecomesTappedFirstTimeEachTurn`).
    pub tapped_this_turn: PerTurnTracked<baylee_core::ids::DamageSourceRef>,
    /// Combat phases begun this turn (`Condition::FirstCombatPhaseOfTurn`).
    pub combat_phases: PerTurnCombatPhases,
    /// Who faced a dilemma this turn, once for each (CR 700.17;
    /// `Condition::FacedDilemmaThisTurn`).
    pub dilemmas_faced: PerTurnTagged<PlayerId, 1020>,
    /// What players did this turn (`Amount::TimesDoneThisTurn`).
    pub deeds: PerTurnTracked<(PlayerId, baylee_cards_dsl::TurnDeed)>,
    /// Cards exiled from a library since triggers were last looked for: the
    /// journal entry of the move, whose spell or ability did it, and the card
    /// as it was in exile, which it may have left again since
    /// (`Trigger::ExiledFromLibraryBy`). Lane "effects2".
    pub library_exiles: PerTurnTagged<(u64, PlayerId, baylee_core::ids::DamageSourceRef), 827>,
    /// Who was dealt noncombat damage on the turn before this one, once for
    /// each (`Condition::NoncombatDamageLastTurn`).
    pub noncombat_damage_last_turn: PerTurnTagged<PlayerId, 1021>,
}

/// One discarded card recorded this turn ([`PerTurn::discard_history`]).
#[derive(Clone, Debug)]
pub struct DiscardHistoryRecord {
    /// Player who discarded the card.
    pub player: PlayerId,
    /// Whether the card's characteristics were known to all players.
    pub known: bool,
    /// Pre-discard hand incarnation.
    pub object: baylee_core::ids::DamageSourceRef,
    /// Frozen snapshot of the card in hand right before discard.
    pub snapshot: std::sync::Arc<crate::object::GameObject>,
}

impl std::hash::Hash for DiscardHistoryRecord {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        (485_u16, self.player, self.known, self.object).hash(state);
        super::hash::sacrifice_snapshot_digest(&self.snapshot).hash(state);
    }
}

/// One `(target, counter kind, placing player)` fact from this turn
/// ([`PerTurn::counter_placers`]).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct CounterPlacerRecord {
    /// Exact permanent incarnation receiving the counter.
    pub target: baylee_core::ids::DamageSourceRef,
    /// Kind of counter placed.
    pub kind: CounterKind,
    /// Player who put the counter on `target`.
    pub by: PlayerId,
}

impl std::hash::Hash for CounterPlacerRecord {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        (373_u16, self.target, self.kind, self.by).hash(state);
    }
}

/// Characteristics relevant to conditions at the time a permanent gained a counter.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct CounterPlacementFact {
    pub target: baylee_core::ids::DamageSourceRef,
    pub kind: CounterKind,
    pub by: PlayerId,
    pub controller: PlayerId,
    pub was_creature: bool,
}

/// One zone change this turn ([`PerTurn::zone_changes`]).
#[derive(Clone, Debug)]
pub struct ZoneChangeRecord {
    /// The object as the incarnation it became in `to` (CR 400.7).
    pub object: baylee_core::ids::DamageSourceRef,
    /// The zone it left; `None` for an object created there (a token).
    pub from: Option<crate::zone::Zone>,
    /// The zone it entered.
    pub to: crate::zone::Zone,
    /// Its owner.
    pub owner: PlayerId,
    /// Who controlled it: as it entered, for an arrival on the battlefield;
    /// as it left, for a departure from it; its owner otherwise.
    pub controller: PlayerId,
    /// Its characteristics as it was: as it entered the battlefield (filled
    /// once every co-arrival is present, `GameState::capture_entry_history`),
    /// as it last existed there for a departure, as it is in `to` otherwise.
    /// `None` only for an arrival whose projection is still pending.
    pub snapshot: Option<std::sync::Arc<crate::object::GameObject>>,
}

impl std::hash::Hash for ZoneChangeRecord {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        (
            371_u16,
            self.object,
            self.from,
            self.to,
            self.owner,
            self.controller,
        )
            .hash(state);
        self.snapshot
            .as_deref()
            .map(super::hash::sacrifice_snapshot_digest)
            .hash(state);
    }
}

/// One spell cast this turn ([`PerTurn::spells_cast_log`]).
#[derive(Clone, Debug)]
pub struct SpellCastRecord {
    /// The spell as the object it was on the stack.
    pub spell: baylee_core::ids::DamageSourceRef,
    /// Who cast it.
    pub caster: PlayerId,
    /// The spell's characteristics as it became cast (CR 601.2i).
    pub snapshot: std::sync::Arc<crate::object::GameObject>,
}

impl std::hash::Hash for SpellCastRecord {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        (372_u16, self.spell, self.caster).hash(state);
        super::hash::sacrifice_snapshot_digest(&self.snapshot).hash(state);
    }
}

/// One activated ability activated this turn
/// ([`PerTurn::activated_abilities_this_turn`]).
#[derive(Clone, Debug)]
pub struct ActivatedAbilityRecord {
    /// Player who activated the ability.
    pub activator: PlayerId,
    /// Source permanent incarnation whose ability was activated.
    pub source: baylee_core::ids::DamageSourceRef,
    /// Frozen snapshot of the source permanent when activated.
    pub snapshot: std::sync::Arc<crate::object::GameObject>,
    /// Activation-time frozen snapshots of object targets chosen across all
    /// target slots (`targets`, `second_targets`, `third_targets`).
    pub target_snapshots: Vec<std::sync::Arc<crate::object::GameObject>>,
}

/// A player and a keyword one of whose abilities they activated this turn
/// ([`PerTurn::keyword_activations`]).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct KeywordActivated {
    /// Who activated it.
    pub player: PlayerId,
    /// The keyword.
    pub kind: baylee_cards_dsl::ActivatedAbilityKind,
}

impl std::hash::Hash for KeywordActivated {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        (980_u16, self.player, self.kind).hash(state);
    }
}

impl PerTurn {
    /// Whether `player` has activated an ability of this keyword this turn.
    #[must_use]
    pub fn keyword_activated(
        &self,
        player: PlayerId,
        kind: baylee_cards_dsl::ActivatedAbilityKind,
    ) -> bool {
        self.keyword_activations
            .items
            .contains(&KeywordActivated { player, kind })
    }
}

/// One targeting event recorded this turn ([`PerTurn::targeted_this_turn`]).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct TargetedRecord {
    /// Exact permanent incarnation (CR 400.7) that became a target.
    pub target: baylee_core::ids::DamageSourceRef,
    /// Controller of the spell or ability that targeted it.
    pub source_controller: PlayerId,
    /// `true` if targeted by a spell, `false` if targeted by an ability.
    pub by_spell: bool,
}

impl std::hash::Hash for ActivatedAbilityRecord {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        (
            603_u16,
            self.activator,
            self.source,
            self.target_snapshots.len(),
        )
            .hash(state);
        super::hash::sacrifice_snapshot_digest(&self.snapshot).hash(state);
        for snap in &self.target_snapshots {
            snap.id.hash(state);
            super::hash::sacrifice_snapshot_digest(snap).hash(state);
        }
    }
}

/// Tagged energy counter loss this turn ([`PerTurn::energy_removed`]).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct EnergyRemovedRecord {
    /// Player who paid or lost energy.
    pub player: PlayerId,
    /// Energy counters removed.
    pub amount: u32,
}

impl std::hash::Hash for EnergyRemovedRecord {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        (601_u16, self.player, self.amount).hash(state);
    }
}

/// Tagged attacker->defender pair this turn ([`PerTurn::opponents_attacked`]).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct OpponentAttackedRecord {
    /// Attacking player.
    pub attacker: PlayerId,
    /// Defending player attacked directly.
    pub defender: PlayerId,
}

impl std::hash::Hash for OpponentAttackedRecord {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        (602_u16, self.attacker, self.defender).hash(state);
    }
}

/// Tagged attacker->defender pair from a player's most recent completed turn
/// ([`crate::state::GameState::last_turn_attacked_players`]).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct LastTurnAttackedRecord {
    /// Player whose last completed turn this records.
    pub attacker: PlayerId,
    /// Player attacked directly during that turn.
    pub defender: PlayerId,
}

impl std::hash::Hash for LastTurnAttackedRecord {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        (604_u16, self.attacker, self.defender).hash(state);
    }
}

/// One spell cast this turn ([`PerTurn::cast_spells_this_turn`]).
#[derive(Clone, Debug)]
pub struct CastSpellRecord {
    /// Exact stack incarnation of the spell that was cast.
    pub source: baylee_core::ids::DamageSourceRef,
    /// Player who cast the spell.
    pub controller: PlayerId,
    /// Frozen snapshot of the spell's characteristics as it was cast.
    pub snapshot: std::sync::Arc<crate::object::GameObject>,
}

impl std::hash::Hash for CastSpellRecord {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        (self.source, self.controller).hash(state);
        super::hash::sacrifice_snapshot_digest(&self.snapshot).hash(state);
    }
}

/// One permanent sacrificed from the battlefield this turn
/// ([`PerTurn::sacrificed_permanents`]).
#[derive(Clone, Debug)]
pub struct SacrificedPermanentRecord {
    /// Exact battlefield incarnation that was sacrificed.
    pub source: baylee_core::ids::DamageSourceRef,
    /// Player who controlled (and therefore sacrificed, CR 701.21a) it.
    pub controller: PlayerId,
    /// Frozen snapshot of its projected characteristics as it left the battlefield.
    pub snapshot: std::sync::Arc<crate::object::GameObject>,
}

impl std::hash::Hash for SacrificedPermanentRecord {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        (self.source, self.controller).hash(state);
        super::hash::sacrifice_snapshot_digest(&self.snapshot).hash(state);
    }
}

/// One block declared this turn ([`PerTurn::blocks`]).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct BlockRecord {
    /// The blocking creature as it was.
    pub blocker: baylee_core::ids::DamageSourceRef,
    /// The creature it blocked as it was.
    pub attacker: baylee_core::ids::DamageSourceRef,
    /// Who controlled the attacker as it became blocked.
    pub attacker_controller: PlayerId,
}

/// One amount of damage dealt this turn ([`PerTurn::damage_log`]).
#[derive(Clone, Debug)]
pub struct DamageLogEntry {
    /// The source as the object it was.
    pub source: baylee_core::ids::DamageSourceRef,
    /// The source as it was when it dealt the damage: its characteristics
    /// and controller then, which "by artifacts" and "red sources you
    /// controlled" are asked of.
    pub snapshot: std::sync::Arc<crate::object::GameObject>,
    /// What was dealt it.
    pub to: crate::event::DamageTarget,
    /// The recipient's incarnation, when it is an object.
    pub to_version: Option<u32>,
    /// How much.
    pub amount: u32,
    /// Combat damage.
    pub combat: bool,
}

impl std::hash::Hash for DamageLogEntry {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        (
            self.source,
            self.to,
            self.to_version,
            self.amount,
            self.combat,
        )
            .hash(state);
    }
}

/// One card played or cast from a graveyard under a
/// `Modifier::PermanentOfEachTypeFromGraveyard` allowance.
///
/// The allowance is the source's, as the object it is (CR 400.7): a Muldrotha
/// that left and came back gives a fresh one.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GraveyardPlay {
    /// Who played it.
    pub player: PlayerId,
    /// The permission's source.
    pub source: ObjectId,
    /// The source's version.
    pub version: u32,
    /// The card's permanent types: `LAND` for a land played, the rest for a
    /// spell cast, of which it used one.
    pub types: baylee_core::types::TypeSet,
}

/// One ability of one object, and how many times it has resolved this turn.
///
/// The object is its id **and** version: an object that changed zones is a
/// new object (CR 400.7), and its abilities have resolved no times yet.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct AbilityResolved {
    /// The ability's source.
    pub source: ObjectId,
    /// The source's version when the ability resolved.
    pub version: u32,
    /// Index into the source's ability list.
    pub index: u32,
    /// Resolutions this turn.
    pub times: u32,
}

/// Runtime lifetime of a permission to play an exact object.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum PlayLifetime {
    /// Expires with the benefiting player's actual turns.
    Turns(baylee_cards_dsl::PlayWindow),
    /// The exact permanent must remain present and prepared (CR 723.3c).
    Prepared(baylee_core::ids::DamageSourceRef),
    /// The exact card incarnation remains exiled, independently of turn boundaries.
    WhileExiled,
    /// Active only while the exact source permanent remains on the battlefield.
    SourceOnBattlefield(baylee_core::ids::DamageSourceRef),
    /// Turn-bounded permission that also grants `ManaSpending::ANY_COLOR` (CR 609.4b).
    AnyColorTurns(baylee_cards_dsl::PlayWindow),
    /// Permanent-exile permission that also grants `ManaSpending::ANY_COLOR` (CR 609.4b).
    AnyColorWhileExiled,
    /// Battlefield-source permission that also grants `ManaSpending::ANY_COLOR` (CR 609.4b).
    AnyColorSourceOnBattlefield(baylee_core::ids::DamageSourceRef),
    /// Active only while its player controls the exact source permanent.
    ControlledSource(baylee_core::ids::DamageSourceRef),
    /// The same, and mana may be spent as though it were of any color.
    AnyColorControlledSource(baylee_core::ids::DamageSourceRef),
}

impl PlayLifetime {
    /// Construct a runtime lifetime from a DSL `PlayWindow`, optional source
    /// incarnation, and `ExileMana::AnyColor` flag.
    #[must_use]
    pub fn from_window(
        window: baylee_cards_dsl::PlayWindow,
        source: Option<baylee_core::ids::DamageSourceRef>,
        any_color: bool,
    ) -> Option<Self> {
        use baylee_cards_dsl::PlayWindow as W;
        Some(match (window, any_color) {
            (W::WhileExiled, false) => Self::WhileExiled,
            (W::WhileExiled, true) => Self::AnyColorWhileExiled,
            (W::WhileSourceOnBattlefield, false) => Self::SourceOnBattlefield(source?),
            (W::WhileSourceOnBattlefield, true) => Self::AnyColorSourceOnBattlefield(source?),
            (W::WhileYouControlSource, false) => Self::ControlledSource(source?),
            (W::WhileYouControlSource, true) => Self::AnyColorControlledSource(source?),
            (w, false) => Self::Turns(w),
            (w, true) => Self::AnyColorTurns(w),
        })
    }

    /// Whether this permission allows spending mana as though it were mana of any color (CR 609.4b).
    #[must_use]
    pub const fn mana_any_color(self) -> bool {
        matches!(
            self,
            Self::AnyColorTurns(_)
                | Self::AnyColorWhileExiled
                | Self::AnyColorSourceOnBattlefield(_)
                | Self::AnyColorControlledSource(_)
        )
    }

    /// Whether this lifetime expires when the benefiting player's upkeep begins.
    #[must_use]
    pub const fn expires_at_upkeep(self) -> bool {
        matches!(
            self,
            Self::Turns(baylee_cards_dsl::PlayWindow::UntilYourNextUpkeep)
                | Self::AnyColorTurns(baylee_cards_dsl::PlayWindow::UntilYourNextUpkeep)
        )
    }

    /// Whether this lifetime expires when the benefiting player's end step begins.
    #[must_use]
    pub const fn expires_at_end_step(self) -> bool {
        matches!(
            self,
            Self::Turns(baylee_cards_dsl::PlayWindow::UntilYourNextEndStep)
                | Self::AnyColorTurns(baylee_cards_dsl::PlayWindow::UntilYourNextEndStep)
        )
    }

    /// The permanent its player must control, if it names one.
    #[must_use]
    pub const fn controlled_source(self) -> Option<baylee_core::ids::DamageSourceRef> {
        match self {
            Self::ControlledSource(source) | Self::AnyColorControlledSource(source) => Some(source),
            _ => None,
        }
    }

    /// Whether this lifetime expires in the cleanup step.
    #[must_use]
    pub const fn expires_at_cleanup(self) -> bool {
        matches!(
            self,
            Self::Turns(baylee_cards_dsl::PlayWindow::ThisTurn)
                | Self::AnyColorTurns(baylee_cards_dsl::PlayWindow::ThisTurn)
        )
    }

    /// Whether this lifetime depended on `source_id` remaining on the battlefield.
    #[must_use]
    pub fn depends_on_departed_source(self, source_id: ObjectId) -> bool {
        matches!(
            self,
            Self::SourceOnBattlefield(src)
            | Self::AnyColorSourceOnBattlefield(src)
            | Self::ControlledSource(src)
            | Self::AnyColorControlledSource(src)
                if src.object == source_id
        )
    }

    /// Advance turn-based lifetimes at the start of the benefiting player's turn;
    /// returns `false` when the permission expires immediately (`UntilYourNextTurn`).
    pub fn advance_turn_start(&mut self) -> bool {
        use baylee_cards_dsl::PlayWindow as W;
        match *self {
            Self::Turns(W::UntilYourNextTurn) | Self::AnyColorTurns(W::UntilYourNextTurn) => false,
            Self::Turns(W::ThroughYourNextTurn) => {
                *self = Self::Turns(W::ThisTurn);
                true
            }
            Self::AnyColorTurns(W::ThroughYourNextTurn) => {
                *self = Self::AnyColorTurns(W::ThisTurn);
                true
            }
            _ => true,
        }
    }
}

impl From<baylee_cards_dsl::PlayWindow> for PlayLifetime {
    fn from(window: baylee_cards_dsl::PlayWindow) -> Self {
        match window {
            baylee_cards_dsl::PlayWindow::WhileExiled => Self::WhileExiled,
            other => Self::Turns(other),
        }
    }
}

/// Permission to play one exact card incarnation (CR 400.7).
/// Its lifetime is independent of per-turn counters.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PlayPermission {
    /// Who may play it.
    pub player: PlayerId,
    /// The card.
    pub card: ObjectId,
    /// The version of `card` the permission was given for.
    pub version: u32,
    /// "Without paying its mana cost" (Dauthi Voidwalker): a spell is cast
    /// through the free-cast path, and X is 0 (CR 107.3b).
    pub free: bool,
    /// Card-specific spending permission, including colorless symbols.
    pub mana_any_type: bool,
    /// "You may **cast** that card" (Ragavan, Nimble Pilferer) rather than
    /// "play": to play a card is to play it as a land or cast it as a spell
    /// (CR 601.1a), and this permission is the second half only, so a land
    /// exiled under it stays where it is (a land is never cast, CR 305.9).
    pub cast_only: bool,
    /// Type restriction on the spell being cast, not the card's front face.
    pub spell_types: Option<baylee_core::types::TypeSet>,
    /// Turn-based expiry or the prepared permanent granting access.
    pub window: PlayLifetime,
}

impl PlayPermission {
    /// Whether this permission is currently active for `player` on `card` at `version`.
    #[must_use]
    pub fn grants_to(
        &self,
        state: &super::GameState,
        player: PlayerId,
        card: ObjectId,
        version: u32,
    ) -> bool {
        if self.card != card || self.version != version {
            return false;
        }
        match self.window {
            PlayLifetime::Prepared(source) => state.prepared_controller(source) == Some(player),
            PlayLifetime::SourceOnBattlefield(source)
            | PlayLifetime::AnyColorSourceOnBattlefield(source) => {
                self.player == player
                    && state.object(source.object).is_some_and(|o| {
                        o.zone == crate::zone::Zone::Battlefield
                            && o.version == source.version
                            && !o.status.contains(crate::object::Status::PHASED_OUT)
                    })
            }
            PlayLifetime::ControlledSource(source)
            | PlayLifetime::AnyColorControlledSource(source) => {
                self.player == player && state.controls_exactly(player, source)
            }
            PlayLifetime::Turns(baylee_cards_dsl::PlayWindow::WhileExiledIf(condition))
            | PlayLifetime::AnyColorTurns(baylee_cards_dsl::PlayWindow::WhileExiledIf(condition)) => {
                self.player == player
                    && crate::eval::condition_holds(state, player, card, *condition)
            }
            PlayLifetime::Turns(_)
            | PlayLifetime::AnyColorTurns(_)
            | PlayLifetime::WhileExiled
            | PlayLifetime::AnyColorWhileExiled => self.player == player,
        }
    }
}

impl PerTurn {
    /// Zeroed counters for `players` seats.
    #[must_use]
    pub fn new(players: usize) -> Self {
        Self {
            untapped_lands_at_start: 0,
            hand_size_at_start: 0,
            other_head: OtherHead::default(),
            main_phases_begun: 0,
            descended: vec![false; players],
            speed_triggered: vec![false; players],
            sacrificed_subtypes: std::collections::BTreeMap::new(),
            revolt: vec![false; players],
            put_nontoken_permanent: vec![false; players],
            improvise_next_spell: vec![false; players],
            next_spell_cost_reduction: vec![0; players],
            instant_or_sorcery_cast: vec![false; players],
            player_damage: std::collections::BTreeSet::new(),
            noncreature_spells: vec![0; players],
            spells_cast: vec![0; players],
            instants_cast: vec![0; players],
            entered_subtypes: vec![baylee_core::types::SubtypeSet::EMPTY; players],
            creatures_entered: vec![0; players],
            pending_entry_history: Vec::new(),
            discarded_to_graveyard: Vec::new(),
            no_more_spells: vec![false; players],
            life_lost: vec![false; players],
            life_lost_amount: vec![0; players],
            life_lost_last_turn: PerTurnTracked::default(),
            life_gained_amount: vec![0; players],
            damage_dealt_to: vec![0; players],
            permanent_damage: Vec::new(),
            damaged_creature_deaths: Vec::new(),
            creatures_died: 0,
            counter_placements: std::collections::BTreeSet::new(),
            draws: vec![0; players],
            drew_in_draw_step: false,
            entered_battlefield: Vec::new(),
            drawn: Vec::new(),
            instruction_drawn: Vec::new(),
            resolved: Vec::new(),
            graveyard_plays: Vec::new(),
            graveyard_allowances_used: Vec::new(),
            entered_graveyard: Vec::new(),
            exile_if_dies: Vec::new(),
            camouflage: false,
            cant_regenerate: Vec::new(),
            attacked: Vec::new(),
            blocks: Vec::new(),
            damage_log: Vec::new(),
            could_have_attacked: Vec::new(),
            wand_of_ith_targets: Vec::new(),
            damage_cant_regenerate_sources: Vec::new(),
            damage_exile_if_dies_sources: Vec::new(),
            tapped_for_ability: Vec::new(),
            skip_draw_step: false,
            skip_main_phases: false,
            skip_combat_phases: false,
            must_block_pairs: PerTurnVec::default(),
            spells_warped: PerTurnVec::default(),
            crimes_committed: PerTurnTracked::default(),
            mana_expended_on_spells: PerTurnTracked::default(),
            extra_phases: PerTurnVec::default(),
            phase_stack_active: PerTurnBool::default(),
            extra_phases_created: PerTurnCount::default(),
            cards_discarded: PerTurnTracked::default(),
            sacrificed_permanents: PerTurnTracked::default(),
            modal_modes_this_turn: PerTurnModalMasks::default(),
            zone_changes: PerTurnTracked::default(),
            spells_cast_log: PerTurnTracked::default(),
            counter_placers: PerTurnTracked::default(),
            counter_placement_facts: PerTurnTracked::default(),
            cast_spells_this_turn: PerTurnTracked::default(),
            track_mana_types_spent: PerTurnTrackedFlag::default(),
            track_cast_origin_zone: PerTurnTrackedFlag::default(),
            track_emerged: PerTurnTrackedFlag::default(),
            track_has_dealt_damage: PerTurnTrackedFlag::default(),
            track_exilers: PerTurnTrackedFlag::default(),
            track_helpers: PerTurnTrackedFlag::default(),
            track_base_pt: PerTurnTrackedFlag::default(),
            surveilled_cards: PerTurnTracked::default(),
            surveilled_seats: PerTurnTracked::default(),
            cards_foretold: PerTurnTracked::default(),
            discard_history: PerTurnTracked::default(),
            extra_draw_occurred: PerTurnExtraDraws::default(),
            attacked_players: PerTurnAttackedPlayers::default(),
            track_last_combat_attacked: PerTurnTrackedFlag::default(),
            energy_removed: PerTurnTracked::default(),
            opponents_attacked: PerTurnTracked::default(),
            attack_powers: PerTurnTracked::default(),
            activated_abilities_this_turn: PerTurnTracked::default(),
            keyword_activations: PerTurnTracked::default(),
            targeted_this_turn: PerTurnTracked::default(),
            tapped_this_turn: PerTurnTracked::default(),
            combat_phases: PerTurnCombatPhases::default(),
            dilemmas_faced: PerTurnTagged::default(),
            deeds: PerTurnTracked::default(),
            library_exiles: PerTurnTagged::default(),
            noncombat_damage_last_turn: PerTurnTagged::default(),
        }
    }

    /// Counts one more resolution of ability `index` of `source` as it is
    /// at `version`, and returns the count with it included.
    pub fn note_resolution(&mut self, source: ObjectId, version: u32, index: u32) -> u32 {
        if let Some(entry) = self
            .resolved
            .iter_mut()
            .find(|e| e.source == source && e.version == version && e.index == index)
        {
            entry.times += 1;
            return entry.times;
        }
        self.resolved.push(AbilityResolved {
            source,
            version,
            index,
            times: 1,
        });
        1
    }

    /// How many times ability `index` of `source` at `version` has resolved
    /// this turn.
    #[must_use]
    pub fn resolutions(&self, source: ObjectId, version: u32, index: u32) -> u32 {
        self.resolved
            .iter()
            .find(|e| e.source == source && e.version == version && e.index == index)
            .map_or(0, |e| e.times)
    }

    /// Spells `player` has cast this turn.
    #[must_use]
    pub fn spells_cast_by(&self, player: PlayerId) -> u32 {
        self.spells_cast
            .get(player.get() as usize)
            .copied()
            .unwrap_or(0)
    }

    /// Records that `player` committed a crime this turn (CR 700.13).
    pub fn note_crime(&mut self, player: PlayerId) {
        if !self.crimes_committed.items.contains(&player) {
            self.crimes_committed.items.push(player);
        }
    }

    /// Whether `player` has committed a crime this turn (CR 700.13).
    #[must_use]
    pub fn committed_crime(&self, player: PlayerId) -> bool {
        self.crimes_committed.items.contains(&player)
    }

    /// Adds `spent` mana spent on a cast spell to `player`'s cumulative turn
    /// total, returning `(previous, total)` (expend, CR 700.14).
    pub fn record_mana_expended(&mut self, player: PlayerId, spent: u32) -> (u32, u32) {
        if let Some((_, total)) = self
            .mana_expended_on_spells
            .items
            .iter_mut()
            .find(|(p, _)| *p == player)
        {
            let prev = *total;
            *total = total.saturating_add(spent);
            (prev, *total)
        } else {
            self.mana_expended_on_spells.items.push((player, spent));
            (0, spent)
        }
    }

    /// Cumulative mana `player` has spent to cast spells this turn (CR 700.14).
    #[must_use]
    pub fn mana_expended_by(&self, player: PlayerId) -> u32 {
        self.mana_expended_on_spells
            .items
            .iter()
            .find(|(p, _)| *p == player)
            .map_or(0, |(_, total)| *total)
    }

    /// Records that `player` cycled or discarded a card this turn (CR 701.9a).
    pub fn note_discard(&mut self, player: PlayerId) {
        if let Some((_, count)) = self
            .cards_discarded
            .items
            .iter_mut()
            .find(|(p, _)| *p == player)
        {
            *count = count.saturating_add(1);
        } else {
            self.cards_discarded.items.push((player, 1));
        }
    }

    /// Total cards `player` has cycled or discarded this turn (CR 701.9a).
    #[must_use]
    pub fn cards_discarded_by(&self, player: PlayerId) -> u32 {
        self.cards_discarded
            .items
            .iter()
            .find(|(p, _)| *p == player)
            .map_or(0, |(_, count)| *count)
    }

    /// Records that `player` foretold a card from hand this turn (CR 702.143a).
    pub fn note_foretell(&mut self, player: PlayerId) {
        if !self.cards_foretold.tracked {
            return;
        }
        if let Some((_, count)) = self
            .cards_foretold
            .items
            .iter_mut()
            .find(|(p, _)| *p == player)
        {
            *count = count.saturating_add(1);
        } else {
            self.cards_foretold.items.push((player, 1));
        }
    }

    /// Total cards `player` has foretold this turn (CR 702.143a).
    #[must_use]
    pub fn cards_foretold_by(&self, player: PlayerId) -> u32 {
        self.cards_foretold
            .items
            .iter()
            .find(|(p, _)| *p == player)
            .map_or(0, |(_, count)| *count)
    }

    /// Clears the object and event history that belongs only to this turn.
    fn clear_turn_history(&mut self) {
        self.pending_entry_history.clear();
        self.entered_battlefield.clear();
        self.drawn.clear();
        self.instruction_drawn.clear();
        self.resolved.clear();
        self.graveyard_plays.clear();
        self.graveyard_allowances_used.clear();
        self.entered_graveyard.clear();
        self.exile_if_dies.clear();
        self.cant_regenerate.clear();
        self.attacked.clear();
        self.blocks.clear();
        self.damage_log.clear();
        self.could_have_attacked.clear();
        self.wand_of_ith_targets.clear();
        self.damage_cant_regenerate_sources.clear();
        self.damage_exile_if_dies_sources.clear();
        self.tapped_for_ability.clear();
        self.permanent_damage.clear();
        self.damaged_creature_deaths.clear();
        self.must_block_pairs.0.clear();
        self.spells_warped.0.clear();
        self.crimes_committed.items.clear();
        self.mana_expended_on_spells.items.clear();
        self.extra_phases.0.clear();
        self.phase_stack_active.0 = false;
        self.extra_phases_created.0 = 0;
        self.cards_discarded.items.clear();
        self.sacrificed_permanents.items.clear();
        self.modal_modes_this_turn.0.clear();
        self.zone_changes.items.clear();
        self.spells_cast_log.items.clear();
        self.counter_placers.items.clear();
        self.counter_placement_facts.items.clear();
        self.cast_spells_this_turn.items.clear();
        self.surveilled_cards.items.clear();
        self.surveilled_seats.items.clear();
        self.cards_foretold.items.clear();
        self.discard_history.items.clear();
        self.extra_draw_occurred.seats.clear();
        self.attacked_players.items.clear();
        self.energy_removed.items.clear();
        self.opponents_attacked.items.clear();
        self.attack_powers.items.clear();
        self.activated_abilities_this_turn.items.clear();
        self.keyword_activations.items.clear();
        self.targeted_this_turn.items.clear();
        self.tapped_this_turn.items.clear();
        self.combat_phases.begun = 0;
        self.dilemmas_faced.0.items.clear();
        self.deeds.items.clear();
        self.library_exiles.0.items.clear();
    }

    /// The players dealt noncombat damage this turn, once for each and in
    /// seat order.
    pub(crate) fn dealt_noncombat_damage(&self) -> Vec<PlayerId> {
        let mut seats: Vec<PlayerId> = self
            .damage_log
            .iter()
            .filter(|entry| !entry.combat && entry.amount > 0)
            .filter_map(|entry| match entry.to {
                crate::event::DamageTarget::Player(player) => Some(player),
                crate::event::DamageTarget::Object(_) => None,
            })
            .collect();
        seats.sort_unstable();
        seats.dedup();
        seats
    }

    /// Resets all counters (called at every turn start).
    #[allow(clippy::too_many_lines)]
    pub fn reset(&mut self) {
        self.clear_turn_history();
        // Every field is named without `..`, including the history cleared
        // above, so adding a field makes this exhaustive reset fail to compile.
        let Self {
            untapped_lands_at_start,
            hand_size_at_start,
            other_head,
            main_phases_begun,
            descended,
            speed_triggered,
            sacrificed_subtypes,
            revolt,
            put_nontoken_permanent,
            improvise_next_spell,
            next_spell_cost_reduction,
            instant_or_sorcery_cast,
            player_damage,
            noncreature_spells,
            draws,
            drew_in_draw_step,
            spells_cast,
            instants_cast,
            entered_subtypes,
            creatures_entered,
            discarded_to_graveyard,
            no_more_spells,
            life_lost,
            life_lost_amount,
            life_lost_last_turn: _,
            life_gained_amount,
            damage_dealt_to,
            creatures_died,
            counter_placements,
            entered_battlefield: _,
            drawn: _,
            instruction_drawn: _,
            resolved: _,
            graveyard_plays: _,
            graveyard_allowances_used: _,
            entered_graveyard: _,
            exile_if_dies: _,
            camouflage,
            cant_regenerate: _,
            attacked: _,
            blocks: _,
            damage_log: _,
            could_have_attacked: _,
            wand_of_ith_targets: _,
            damage_cant_regenerate_sources: _,
            damage_exile_if_dies_sources: _,
            tapped_for_ability: _,
            skip_draw_step,
            skip_main_phases,
            skip_combat_phases,
            pending_entry_history: _,
            permanent_damage: _,
            damaged_creature_deaths: _,
            must_block_pairs: _,
            spells_warped: _,
            crimes_committed: _,
            mana_expended_on_spells: _,
            extra_phases: _,
            phase_stack_active: _,
            extra_phases_created: _,
            cards_discarded: _,
            sacrificed_permanents: _,
            modal_modes_this_turn: _,
            zone_changes: _,
            spells_cast_log: _,
            counter_placers: _,
            counter_placement_facts: _,
            cast_spells_this_turn: _,
            track_mana_types_spent: _,
            track_cast_origin_zone: _,
            track_emerged: _,
            track_has_dealt_damage: _,
            track_exilers: _,
            track_helpers: _,
            track_base_pt: _,
            surveilled_cards: _,
            surveilled_seats: _,
            cards_foretold: _,
            discard_history: _,
            extra_draw_occurred: _,
            attacked_players: _,
            track_last_combat_attacked: _,
            energy_removed: _,
            opponents_attacked: _,
            attack_powers: _,
            activated_abilities_this_turn: _,
            keyword_activations: _,
            targeted_this_turn: _,
            tapped_this_turn: _,
            combat_phases: _,
            dilemmas_faced: _,
            deeds: _,
            library_exiles: _,
            noncombat_damage_last_turn: _,
        } = self;
        *untapped_lands_at_start = 0;
        *hand_size_at_start = 0;
        *other_head = OtherHead::default();
        *main_phases_begun = 0;
        descended.fill(false);
        speed_triggered.fill(false);
        sacrificed_subtypes.clear();
        revolt.fill(false);
        put_nontoken_permanent.fill(false);
        improvise_next_spell.fill(false);
        next_spell_cost_reduction.fill(0);
        instant_or_sorcery_cast.fill(false);
        player_damage.clear();
        noncreature_spells.fill(0);
        draws.fill(0);
        *drew_in_draw_step = false;
        spells_cast.fill(0);
        instants_cast.fill(0);
        entered_subtypes.fill(baylee_core::types::SubtypeSet::EMPTY);
        creatures_entered.fill(0);
        discarded_to_graveyard.clear();
        no_more_spells.fill(false);
        life_lost.fill(false);
        life_lost_amount.fill(0);
        life_gained_amount.fill(0);
        damage_dealt_to.fill(0);
        *creatures_died = 0;
        counter_placements.clear();
        *camouflage = false;
        *skip_draw_step = false;
        *skip_main_phases = false;
        *skip_combat_phases = false;
    }
}

/// What the turn before this one was, kept for CR 502.2.
///
/// Two numbers rather than a whole `PerTurn` snapshot: the untap step asks
/// exactly one question of the previous turn, and copying every counter to
/// answer it would put a per-seat allocation on every turn boundary.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PreviousTurn {
    /// Whose turn it was.
    pub active: PlayerId,
    /// How many spells that player cast, or the larger individual count
    /// on the active team for a shared turn (CR 502.2a).
    pub spells_cast: u32,
    /// How many spells every player together cast during it — the
    /// werewolves' "if no spells were cast last turn".
    pub spells_by_all: u32,
    /// The most spells any one player cast during it — "if a player cast
    /// two or more spells last turn".
    pub most_by_one: u32,
}
