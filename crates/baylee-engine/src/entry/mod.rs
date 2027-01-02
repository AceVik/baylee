//! Entry replacements which must finish before an object reaches the battlefield.
mod attacking;
mod auras;
mod battles;
mod choices;
mod commit;
mod copying;
mod counters;
mod departure;
mod equilibrium;
mod forms;
mod sagas;
pub(crate) mod scoped;
mod tapping;
mod timestamps;
#[cfg(feature = "test-support")]
pub use choices::{advance, answer, next_question};
#[cfg(not(feature = "test-support"))]
pub(crate) use choices::{advance, answer, next_question};
use commit::{finish, sacrifice};
use copying::{answer_copy, copy_question};
pub(crate) use counters::drain_all_counters;
pub(crate) use departure::refresh_after_departure;
pub(crate) use equilibrium::after_entry;
pub(crate) use tapping::handles as is_orientation_modifier;

use std::collections::{BTreeSet, VecDeque};
use std::hash::{Hash, Hasher};

use baylee_cards_dsl::{AbilityDef, CopyMod, CounterKind, EnterModifier, Filter};
use baylee_core::ids::{ObjectId, PlayerId};

use crate::{
    choice::{
        ArrangePile, ArrangePlace, ArrangePrompt, ChoicePrompt, Pending, PlayerAction, YesNoPrompt,
    },
    event::{Cause, GameEvent},
    state::{CardLookup, GameState},
    zone::{Zone, ZoneLocation, ZonePosition},
};

#[derive(Clone, Debug, Default)]
#[doc(hidden)]
pub struct Entries {
    pending: VecDeque<Attempt>,
    /// Co-arrivals retained until every pre-entry decision has been made.
    ready: VecDeque<Attempt>,
    counter_transaction: bool,
    simultaneous_members: BTreeSet<ObjectId>,
    /// Restore the entrant's place in the cohort after its final host decision.
    aura_host_index: Option<usize>,
    /// Lookup only; the queue is the authoritative ordered pending state.
    pending_objects: BTreeSet<ObjectId>,
    /// Derived queue caches: insertion/departure invalidates the APNAP order.
    order_prepared: bool,
    simple_order: bool,
    /// All participants of the current entry instruction, including arrivals
    /// already committed internally. Built incrementally, never rescanned per token.
    event_objects: BTreeSet<ObjectId>,
    question: Option<Question>,
    committing: Option<ObjectId>,
    /// A choice being evaluated synchronously for one prospective entry.
    /// Cleared before publishing any question or committing an arrival.
    evaluating_player: Option<(baylee_core::ids::DamageSourceRef, PlayerId)>,

    putter: Option<PlayerId>,
    after: VecDeque<AfterEntry>,
    chosen_entry: Option<ObjectId>,
    /// The instructions being carried out that give what enters counters.
    scoped_counters: Vec<scoped::EntersWith>,
    /// Permanents their controller sacrifices in the event the staged cards
    /// enter in ([`Entries::sacrifice_as_staged_enter`]).
    leaving: Vec<(PlayerId, baylee_core::ids::DamageSourceRef)>,
}

#[derive(Clone, Debug, Hash)]
struct AfterEntry {
    player: PlayerId,
    remaining: u32,
}

#[derive(Clone, Copy, Debug, Default)]
struct EntryKeywordState {
    initialized: bool,
    riot_remaining: u8,
    unleash_remaining: u8,
    riot_haste: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum TributeState {
    None,
    Ask(PlayerId, u16),
    Paid,
}

#[derive(Clone, Debug)]
#[allow(clippy::struct_excessive_bools)]
struct Attempt {
    object: ObjectId,
    version: u32,
    controller: PlayerId,
    putter: PlayerId,
    applied: Vec<(
        baylee_core::ids::DamageSourceRef,
        baylee_cards_dsl::ReplacementRule,
    )>,
    tapped: bool,
    sacrifices_after: u32,
    own_first: bool,
    position: ZonePosition,
    cause: Cause,
    modifiers: &'static [EnterModifier],
    next: usize,
    refusal: Option<Refusal>,
    sacrifices: Option<u32>,
    chosen_number: Option<u8>,
    chosen_mode: Option<u8>,
    player_chosen_modes: Vec<(PlayerId, u8)>,
    chosen_subtype: Option<baylee_core::ids::SubtypeId>,
    chosen_player: Option<PlayerId>,
    second_chosen_player: Option<PlayerId>,
    secret_chosen_player: Option<PlayerId>,
    secret_chosen_number: Option<u8>,
    battle_protector: Option<PlayerId>,
    saga_chapter: Option<u8>,
    kw_choices: EntryKeywordState,
    tribute: TributeState,
    counters: Vec<(Option<PlayerId>, CounterKind, u16)>,
    counter_plans: Vec<crate::replacement::counter_order::CounterPlacementPlan>,
    counters_prepared: bool,
    /// Loyalty counters a compleated planeswalker still loses once every other
    /// replacement has applied ([`counters::take_compleated`]).
    compleated_minus: u16,
    counter_caps: Vec<(CounterKind, u16)>,
    next_counter: usize,
    copy: CopyStatus,
    preview_effects: Vec<baylee_core::ids::EffectId>,
    controller_override: Option<PlayerId>,
    instead_destination: Option<baylee_cards_dsl::EntryInsteadZone>,
    entry_type_pt: Vec<(
        baylee_core::types::TypeSet,
        &'static [baylee_core::ids::SubtypeId],
        i16,
        i16,
    )>,
    applied_effects: Vec<baylee_core::ids::EffectId>,
    applied_self_replace: bool,
    applied_own_control: bool,
    zone_play_rider: baylee_cards_dsl::ZonePlayCastRider,
    /// "Instead it enters tapped and attacking".
    attacking: attacking::Attacking,
}

impl Attempt {
    #[allow(clippy::too_many_arguments)]
    fn pending(
        object: ObjectId,
        version: u32,
        controller: PlayerId,
        putter: PlayerId,
        tapped: bool,
        position: ZonePosition,
        cause: Cause,
        modifiers: &'static [EnterModifier],
        lost: bool,
    ) -> Self {
        Self {
            object,
            version,
            controller,
            putter,
            applied: Vec::new(),
            tapped,
            sacrifices_after: 0,
            own_first: false,
            position,
            cause,
            modifiers,
            next: 0,
            refusal: None,
            sacrifices: None,
            chosen_number: None,
            chosen_mode: None,
            player_chosen_modes: Vec::new(),
            chosen_subtype: None,
            chosen_player: None,
            second_chosen_player: None,
            secret_chosen_player: None,
            secret_chosen_number: None,
            battle_protector: None,
            saga_chapter: None,
            kw_choices: EntryKeywordState::default(),
            tribute: TributeState::None,
            counters: Vec::new(),
            counter_plans: Vec::new(),
            counters_prepared: false,
            compleated_minus: 0,
            counter_caps: Vec::new(),
            next_counter: 0,
            copy: if lost {
                CopyStatus::None
            } else {
                CopyStatus::Pending
            },
            preview_effects: Vec::new(),
            controller_override: None,
            instead_destination: None,
            entry_type_pt: Vec::new(),
            applied_effects: Vec::new(),
            applied_self_replace: false,
            applied_own_control: false,
            zone_play_rider: baylee_cards_dsl::ZonePlayCastRider::None,
            attacking: attacking::Attacking::No,
        }
    }

    const fn is_cancelled(&self) -> bool {
        self.refusal.is_some() || self.instead_destination.is_some()
    }
}

impl Hash for Attempt {
    #[allow(clippy::too_many_lines)]
    fn hash<H: Hasher>(&self, h: &mut H) {
        let Self {
            object,
            version,
            controller,
            putter,
            applied,
            tapped,
            sacrifices_after,
            own_first,
            position,
            cause,
            modifiers,
            next,
            refusal,
            sacrifices,
            chosen_number,
            chosen_mode,
            player_chosen_modes,
            chosen_subtype,
            chosen_player,
            second_chosen_player,
            secret_chosen_player,
            secret_chosen_number,
            battle_protector,
            saga_chapter,
            kw_choices,
            tribute,
            counters,
            counter_plans,
            counters_prepared,
            compleated_minus,
            counter_caps,
            next_counter,
            copy,
            preview_effects,
            controller_override,
            instead_destination,
            entry_type_pt,
            applied_effects,
            applied_self_replace,
            applied_own_control,
            zone_play_rider,
            attacking,
        } = self;
        object.hash(h);
        version.hash(h);
        controller.hash(h);
        putter.hash(h);
        applied.hash(h);
        tapped.hash(h);
        sacrifices_after.hash(h);
        own_first.hash(h);
        position.hash(h);
        cause.hash(h);
        modifiers.hash(h);
        next.hash(h);
        refusal.hash(h);
        sacrifices.hash(h);
        chosen_number.hash(h);
        if let Some(sub) = chosen_subtype {
            sub.hash(h);
        }
        if let Some(player) = chosen_player {
            player.hash(h);
        }
        if let Some(number) = secret_chosen_number {
            (255_u8, 552_u16, 1_u8, number).hash(h);
        }
        if let Some(player) = secret_chosen_player {
            (255_u8, 552_u16, 2_u8, player).hash(h);
        }
        if let Some(player) = second_chosen_player {
            (255_u8, 552_u16, 3_u8, player).hash(h);
        }
        battle_protector.hash(h);
        // Folded in only when set (Read-Ahead Sagas, CR 702.155b), preserving
        // recorded hashes on entries that never choose a starting chapter.
        if let Some(chapter) = saga_chapter {
            chapter.hash(h);
        }
        if let Some(mode) = chosen_mode {
            (514_u16, 1_u8, mode).hash(h);
        }
        if !player_chosen_modes.is_empty() {
            (514_u16, 2_u8, player_chosen_modes).hash(h);
        }
        if kw_choices.riot_remaining > 0
            || kw_choices.unleash_remaining > 0
            || kw_choices.riot_haste
        {
            (
                kw_choices.riot_remaining,
                kw_choices.unleash_remaining,
                kw_choices.riot_haste,
            )
                .hash(h);
        }
        if *tribute != TributeState::None {
            tribute.hash(h);
        }
        counters.hash(h);
        counter_plans.hash(h);
        counters_prepared.hash(h);
        counter_caps.hash(h);
        next_counter.hash(h);
        copy.hash(h);
        preview_effects.hash(h);
        if controller_override.is_some()
            || instead_destination.is_some()
            || !entry_type_pt.is_empty()
            || !applied_effects.is_empty()
            || *applied_self_replace
            || *applied_own_control
        {
            (
                583_u16,
                controller_override,
                instead_destination,
                entry_type_pt,
                applied_effects,
                applied_self_replace,
                applied_own_control,
            )
                .hash(h);
        }
        // Folded in only when a deferred graveyard/exile land play carries a
        // post-entry rider (Serra Paragon / Eighth Doctor), keeping unrelated
        // entry hashes bit-identical (reserved tag 573).
        if *zone_play_rider != baylee_cards_dsl::ZonePlayCastRider::None {
            (573_u16, zone_play_rider).hash(h);
        }
        if *attacking != attacking::Attacking::No {
            (255_u8, 744_u16, attacking).hash(h);
        }
        if *compleated_minus > 0 {
            (987_u16, compleated_minus).hash(h);
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Refusal {
    Graveyard,
    StayInZone,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum CopyStatus {
    Pending,
    None,
    Handled,
}

#[derive(Clone, Debug, Hash)]
enum Question {
    BattleProtector,
    AuraHost,
    Counters,
    TapLife(u16),
    TapCounters {
        kind: CounterKind,
        amount: u16,
    },
    TapReveal {
        satisfied: bool,
    },
    Number,
    ChooseMode {
        count: u8,
    },
    EachPlayerChooseMode {
        player: PlayerId,
        remaining: Vec<PlayerId>,
        count: u8,
    },
    Shape {
        choices: &'static [&'static [CopyMod]],
    },
    Replacement,
    EntryOrder,
    AfterSacrifice,
    Copy {
        index: u32,
        mods: &'static [CopyMod],
        until_eot: bool,
    },
    AcceptSacrifice {
        options: Vec<ObjectId>,
        count: u32,
    },
    Sacrifice {
        options: Vec<ObjectId>,
        remaining: u32,
        chosen: Vec<ObjectId>,
    },
    SacrificeCount {
        options: Vec<ObjectId>,
    },
    Discard,
    DiscardDestination {
        card: ObjectId,
    },
    ExileFromGraveyard {
        count: u32,
    },
    ChooseCounter {
        kinds: &'static [CounterKind],
        remaining: u32,
    },
    PayLifeUpTo,
    GraveyardOrder,
    /// Amplify hand-reveal choice (CR 702.38a, CR 702.38b).
    Amplify {
        factor: u8,
    },
    /// Devour sacrifice choice (CR 702.82a–c).
    Devour {
        factor: u8,
    },
    /// Read-ahead starting chapter choice (CR 702.155b, CR 715.3b).
    ReadAhead,
    /// Riot +1/+1 counter vs. haste choice (CR 702.136a–b).
    Riot,
    /// Unleash optional +1/+1 counter choice (CR 702.98a).
    Unleash,
    /// Tribute multiplayer opponent choice (CR 702.104a).
    TributeOpponent {
        counters: u16,
    },
    /// Tribute opponent yes/no counter placement choice (CR 702.104a–b).
    Tribute {
        counters: u16,
    },
    /// Pre-counter entry subtype choice (`CR 614.12`, *Banner of Kinship*).
    EntrySubtype,
    /// Pre-counter entry player/opponent choice (`CR 614.12`, *Canker Abomination*).
    EntryPlayer,
    /// Choosing an opponent under whose control this permanent enters (*Xantcha*, *Captive Audience*).
    EntryControllerOpponent,
    /// Secretly choose a number as this permanent enters (*Ominous Lockbox*).
    SecretNumber,
    /// Secretly choose an opponent as this permanent enters (*Guardian Archon*, *Stalking Leonin*).
    SecretOpponent,
    /// Choose the first of two players as this permanent enters (*Bitter Feud*, *Sower of Discord*).
    EntryFirstOfTwoPlayers,
    /// Choose the second distinct player as this permanent enters.
    EntrySecondOfTwoPlayers {
        first: PlayerId,
    },
    /// Choose which opponent chooses a creature type (*Callous Oppressor* in multiplayer).
    EntryOpponentForSubtype,
    /// Chosen opponent chooses a creature type (*Callous Oppressor*).
    EntrySubtypeBy(PlayerId),
    /// Choose which opponent's library is inspected for its most prevalent creature type (*Favored Enemy*).
    EntryOpponentLibraryType,
    /// Controller breaks a tie among most-prevalent creature types (*Favored Enemy*).
    EntrySubtypeTie {
        options: Vec<baylee_core::ids::SubtypeId>,
    },
    // Lane "faults": which player, then which permanent of theirs, a creature
    // entering attacking attacks.
    AttackPlayer,
    AttackPermanent,
}

impl Hash for Entries {
    fn hash<H: Hasher>(&self, h: &mut H) {
        self.pending.hash(h);
        self.ready.hash(h);
        self.counter_transaction.hash(h);
        self.question.hash(h);
        self.committing.hash(h);
        // `evaluating_player` is scoped to synchronous entry evaluation and
        // cleared before a question or a committed state can be observed.
        self.after.hash(h);
        self.chosen_entry.hash(h);
        if !self.simultaneous_members.is_empty() {
            self.simultaneous_members.hash(h);
            self.aura_host_index.hash(h);
        }
        if !self.scoped_counters.is_empty() {
            (863_u16, &self.scoped_counters).hash(h);
        }
        if !self.leaving.is_empty() {
            (864_u16, &self.leaving).hash(h);
        }
        // Event participants affect replacement choices only while an arrival is pending.
        if !self.pending.is_empty() {
            self.event_objects.hash(h);
        }
    }
}

impl Entries {
    pub(crate) fn evaluating_player(
        &self,
        source: baylee_core::ids::DamageSourceRef,
    ) -> Option<PlayerId> {
        self.evaluating_player
            .and_then(|(reference, player)| (reference == source).then_some(player))
    }

    #[doc(hidden)]
    pub fn begin_event(&mut self, _seq: u64, putter: Option<PlayerId>) {
        if self.pending.is_empty() && self.ready.is_empty() && self.question.is_none() {
            self.event_objects.clear();
            self.counter_transaction = false;
            self.simultaneous_members.clear();
            self.putter = putter;
        }
    }
    /// Stage an explicit simultaneous entry instead of letting ordinary
    /// entrants move before a sibling's pre-entry choices (CR 303.4f, 614.12).
    pub(crate) fn stage_simultaneous(&mut self, cards: &[ObjectId]) {
        self.simultaneous_members.extend(cards.iter().copied());
        self.event_objects.extend(cards.iter().copied());
    }

    /// `player` sacrifices `permanent` in the event the staged cards enter in:
    /// it is still there while they settle how they enter (CR 614.12), and gone
    /// before the first of them has entered.
    pub(crate) fn sacrifice_as_staged_enter(
        &mut self,
        player: PlayerId,
        permanent: baylee_core::ids::DamageSourceRef,
    ) {
        self.leaving.push((player, permanent));
    }

    /// A card of the cohort that turned out not to enter: it waits for
    /// nobody, and a later move of it is its own.
    pub(crate) fn unstage(&mut self, id: ObjectId) {
        self.simultaneous_members.remove(&id);
        self.event_objects.remove(&id);
    }

    /// Forgets the place in the cohort of an Aura that no longer waits for the
    /// answer about its host: its player left, or the event is over.
    /// `COMPAT(rules_revision 6)`: below it the place stayed noted, and the
    /// answer about a later arrival took it.
    fn forget_aura_place(&mut self, rules_revision: u16) {
        if rules_revision >= 6 {
            self.aura_host_index = None;
        }
    }

    #[cfg(test)]
    pub(crate) fn staged(&self) -> usize {
        self.simultaneous_members.len()
    }

    pub(crate) fn committing_simultaneous(&self, id: ObjectId) -> bool {
        self.committing == Some(id) && self.simultaneous_members.contains(&id)
    }

    pub(crate) fn copying(&self) -> Option<(ObjectId, &'static [CopyMod])> {
        let Question::Copy { mods, .. } = self.question.as_ref()? else {
            return None;
        };
        Some((self.pending.front()?.object, mods))
    }
    /// The permanent whose pre-entry player choice is currently being asked.
    pub(crate) fn choosing_player(&self) -> Option<(ObjectId, PlayerId)> {
        if !matches!(self.question, Some(Question::EntryPlayer)) {
            return None;
        }
        let entry = self.pending.front()?;
        Some((entry.object, entry.controller))
    }

    pub(crate) fn choosing_aura_host(&self) -> Option<ObjectId> {
        if matches!(self.question, Some(Question::AuraHost)) {
            return self.pending.front().map(|entry| entry.object);
        }
        None
    }

    pub(crate) fn has_after(&self) -> bool {
        !self.after.is_empty()
    }
    pub(crate) fn set_putter(&mut self, player: PlayerId) {
        self.putter = Some(player);
    }
    /// The player putting permanents onto the battlefield in the current
    /// event: the controller of the resolving spell or ability, the player
    /// playing a land. `None` where no event named one.
    pub(crate) const fn putter(&self) -> Option<PlayerId> {
        self.putter
    }
    pub(crate) fn waiting(&self) -> bool {
        self.question.is_some()
    }
    #[doc(hidden)]
    pub fn contains(&self, id: ObjectId) -> bool {
        self.pending_objects.contains(&id)
    }
}

fn modifiers(state: &GameState, id: ObjectId) -> &'static [EnterModifier] {
    let Some(object) = state.object(id) else {
        return &[];
    };
    let Some(face) = object.printed_face() else {
        return &[];
    };
    state
        .bases
        .card(face.card())
        .and_then(|card| card.faces.get(usize::from(face.face())))
        .map_or(&[], |face| face.enter_modifiers)
}

/// Printed entry text after projecting the prospective permanent's ability loss.
fn projected_modifiers(state: &GameState, id: ObjectId) -> &'static [EnterModifier] {
    let Some(object) = state.object(id) else {
        return &[];
    };
    let prospective = prospective_battlefield(object);
    let plan = crate::layers::LayerPlan::before_entries(&state.effects, unavailable(state));
    let projection = crate::layers::recompute_with(state, &prospective, &plan);
    if projection.characteristics.rules_text_lost
        || projection.characteristics.abilities_lost.is_some()
    {
        &[]
    } else {
        modifiers(state, id)
    }
}

fn copy_clause(
    state: &GameState,
    id: ObjectId,
) -> Option<(u32, baylee_cards_dsl::TargetSpec, &'static [CopyMod], bool)> {
    state
        .object(id)?
        .printed_abilities(state.bases.as_ref())
        .iter()
        .enumerate()
        .find_map(|(index, ability)| match ability {
            AbilityDef::CopyOnEnter { target, mods } => Some((
                u32::try_from(index).expect("ability index fits"),
                *target,
                *mods,
                false,
            )),
            AbilityDef::CopyOnEnterUntilEot { target, mods } => Some((
                u32::try_from(index).expect("ability index fits"),
                *target,
                *mods,
                true,
            )),
            _ => None,
        })
}

const ENTRY_CHOICE_KEYWORDS: baylee_cards_dsl::KeywordSet =
    baylee_cards_dsl::KeywordSet::RIOT.union(baylee_cards_dsl::KeywordSet::UNLEASH);

pub(super) fn may_have_keyword_entry(state: &GameState, id: ObjectId) -> bool {
    state
        .object(id)
        .is_some_and(|o| (o.base.keywords.bits() & ENTRY_CHOICE_KEYWORDS.bits()) != 0)
        || state.effects.iter().any(|fx| match fx.modifier {
            baylee_cards_dsl::Modifier::AddKeyword(kw)
            | baylee_cards_dsl::Modifier::AddKeywordIfCountersAtLeast { keywords: kw, .. } => {
                (kw.bits() & ENTRY_CHOICE_KEYWORDS.bits()) != 0
            }
            _ => false,
        })
}

pub(crate) fn has_pre_counter_choice(modifiers: &[EnterModifier]) -> bool {
    let has_counters = modifiers.iter().any(|m| {
        matches!(
            m,
            EnterModifier::WithCounters { .. } | EnterModifier::WithCountersIf { .. }
        )
    });
    has_counters
        && modifiers.iter().any(|m| {
            matches!(
                m,
                EnterModifier::ChooseSubtype
                    | EnterModifier::ChooseSubtypeFrom(_)
                    | EnterModifier::ChooseBasicLandType
                    | EnterModifier::ChooseOpponent
                    | EnterModifier::ChooseAnyPlayer
            )
        })
}

fn needs_before_entry(state: &GameState, modifier: &EnterModifier) -> bool {
    // "As this enters, choose a player" is a replacement effect whose choice
    // is made before the permanent enters (CR 614.1c, 614.12a).
    // COMPAT(rules_revision 1): below it the player was chosen after the
    // move, unless a counter choice of the same permanent waited for it.
    (state.rules_revision >= 1
        && matches!(
            modifier,
            EnterModifier::ChooseOpponent | EnterModifier::ChooseAnyPlayer
        ))
        || tapping::handles(modifier)
        || matches!(
            modifier,
            EnterModifier::ChooseNumber { .. }
                | EnterModifier::ChooseNumberAtRandom { .. }
                | EnterModifier::SecretlyChooseNumber { .. }
                | EnterModifier::SecretlyChooseOpponent
                | EnterModifier::ChooseTwoPlayers
                | EnterModifier::OpponentChoosesCreatureType
                | EnterModifier::NoteMostPrevalentCreatureTypeInOpponentLibrary
                | EnterModifier::ChooseMode(_)
                | EnterModifier::EachPlayerChooseMode(_)
                | EnterModifier::ChooseShape(_)
                | EnterModifier::SacrificeOrGraveyard { .. }
                | EnterModifier::DiscardOrGraveyard(_)
                | EnterModifier::SacrificeForPowerToughness(_)
                | EnterModifier::ExileFromGraveyardXOrGraveyard(_)
                | EnterModifier::ChooseCounterPerEntryCount(_)
                | EnterModifier::PayLifeUpTo(_)
                | EnterModifier::SacrificeOthers(_)
                | EnterModifier::Amplify(_)
                | EnterModifier::Suspected
                | EnterModifier::Tribute(_)
                | EnterModifier::EntersUnderChosenOpponentControl
        )
}

pub(crate) fn set_chosen_number(state: &mut GameState, id: ObjectId, number: u8, acquisition: u64) {
    if let Some(object) = state.object_mut(id) {
        object
            .riders
            .retain(|rider| !matches!(rider, crate::object::Rider::ChosenNumber { acquisition: previous, .. } if *previous == acquisition));
        object.riders.push(crate::object::Rider::ChosenNumber {
            acquisition,
            number,
        });
    }
    state.invalidate_projections();
}

/// Returns true when the move is deferred. Setup deliberately installs its fixtures directly.
pub(crate) fn defer(
    state: &mut GameState,
    id: ObjectId,
    position: ZonePosition,
    cause: Cause,
) -> bool {
    if state.entries.committing == Some(id) {
        state.entries.committing = None;
        return false;
    }
    if cause == Cause::Setup {
        return false;
    }
    if state.entries.contains(id) {
        return true;
    }
    state.entries.event_objects.insert(id);
    let mut modifiers = modifiers(state, id);
    let copy = copy_clause(state, id);
    let external = equilibrium::exists_for(state, id);
    let aura = auras::needs_choice(state, id);
    let mut counter_entry = counters::needs_entry(state, id)
        || battles::needs_entry(state, id)
        || sagas::needs_entry(state, id);
    let maybe_kw_entry = may_have_keyword_entry(state, id);
    state.entries.counter_transaction |= counter_entry;
    let simultaneous = state.entries.simultaneous_members.contains(&id);
    if !simultaneous
        && !aura
        && !external
        && !counter_entry
        && !maybe_kw_entry
        && copy.is_none()
        && !modifiers
            .iter()
            .any(|modifier| needs_before_entry(state, modifier))
    {
        return false;
    }
    let Some(object) = state.object(id) else {
        return false;
    };
    let prospective = prospective_battlefield(object);
    let plan = crate::layers::LayerPlan::before_entries(&state.effects, unavailable(state));
    let projected = crate::layers::recompute_with(state, &prospective, &plan);
    let kw_entry = (projected.characteristics.keywords.bits() & ENTRY_CHOICE_KEYWORDS.bits()) != 0;
    counter_entry |= kw_entry;
    let lost = projected.characteristics.rules_text_lost
        || projected.characteristics.abilities_lost.is_some();
    if lost {
        modifiers = &[];
    }
    if !simultaneous
        && (lost || copy.is_none())
        && !modifiers
            .iter()
            .any(|modifier| needs_before_entry(state, modifier))
        && !external
        && !aura
        && !counter_entry
    {
        return false;
    }
    let attempt = Attempt::pending(
        id,
        object.version,
        projected.controller,
        state.entries.putter.unwrap_or(object.controller),
        object.status.contains(crate::object::Status::TAPPED),
        position,
        cause,
        modifiers,
        lost,
    );
    state.entries.counter_transaction |= kw_entry;
    state.entries.pending_objects.insert(id);
    state.entries.order_prepared = false;
    state.entries.pending.push_back(attempt);
    true
}

/// Identity a successful battlefield move will create, even while its entry
/// replacements are waiting. Callers must check the zone and incarnation again
/// before acting: an entry can be denied or the permanent can leave meanwhile.
pub(crate) fn battlefield_reference(
    state: &GameState,
    id: ObjectId,
) -> Option<baylee_core::ids::DamageSourceRef> {
    let object = state.object(id)?;
    let version = if object.zone == Zone::Battlefield {
        object.version
    } else {
        state
            .entries
            .pending
            .iter()
            .chain(&state.entries.ready)
            .find(|entry| entry.object == id && entry.version == object.version)?
            .version
            .wrapping_add(1)
    };
    Some(baylee_core::ids::DamageSourceRef {
        object: id,
        version,
    })
}

/// A resolving search/reanimation can attach its entry counters to a deferred move.
pub(crate) fn put_counters(
    state: &mut GameState,
    by: PlayerId,
    id: ObjectId,
    kind: CounterKind,
    n: u16,
) {
    if n == 0 {
        return;
    }
    if let Some(entry) = state
        .entries
        .pending
        .iter_mut()
        .find(|entry| entry.object == id)
    {
        entry.counters.push((Some(by), kind, n));
    } else if state
        .object(id)
        .is_some_and(|o| o.zone == Zone::Battlefield)
    {
        crate::replacement::put_counters_by(state, by, id, kind, n);
    }
}

/// Clone `object` as a prospective battlefield permanent for pre-entry layer
/// projection. Preserves the stack version when entering from the stack so
/// CR 400.7b resolution effects (`EffectFilter::ObjectIs(id, stack_ver)`)
/// apply before `EffectTable::follow_into_permanent` runs inside `move_object`.
pub(super) fn prospective_battlefield(
    object: &crate::object::GameObject,
) -> crate::object::GameObject {
    let mut prospective = object.clone();
    let from_stack = prospective.zone == Zone::Stack;
    prospective.zone = Zone::Battlefield;
    if !from_stack {
        prospective.version = prospective.version.wrapping_add(1);
    }
    prospective
}

pub(crate) fn unavailable(state: &GameState) -> &BTreeSet<ObjectId> {
    &state.entries.event_objects
}

fn options(state: &GameState, entry: &Attempt, filter: &Filter, hand: bool) -> Vec<ObjectId> {
    let unavailable = unavailable(state);
    let ids: Vec<_> = if hand {
        state
            .zones
            .list(ZoneLocation::Hand(entry.controller))
            .clone()
    } else {
        state.battlefield_seen().collect()
    };
    ids.into_iter()
        .filter(|id| *id != entry.object && !unavailable.contains(id))
        // What this very event sacrifices can't be given up once more.
        .filter(|id| !state.entries.leaving.iter().any(|(_, r)| r.object == *id))
        .filter(|id| {
            state.object(*id).is_some_and(|object| {
                (hand
                    || (object.controller == entry.controller
                        && state.can_be_sacrificed(*id, None)))
                    && crate::eval::matches(filter, state, object, entry.controller, entry.object)
            })
        })
        .collect()
}

/// Entry counters without a named placing player belong to the entering
/// object's controller (CR 122.6a), after entry control replacements.
pub(crate) fn put_entry_counters(state: &mut GameState, id: ObjectId, kind: CounterKind, n: u16) {
    if n == 0 {
        return;
    }
    if let Some(entry) = state
        .entries
        .pending
        .iter_mut()
        .find(|entry| entry.object == id)
    {
        entry.counters.push((None, kind, n));
    } else if let Some(controller) = state
        .object(id)
        .filter(|object| object.zone == Zone::Battlefield)
        .map(|object| object.controller)
    {
        crate::replacement::put_counters_by(state, controller, id, kind, n);
    }
}

pub(super) fn attach_zone_play_rider(
    object: &mut crate::object::GameObject,
    rider: baylee_cards_dsl::ZonePlayCastRider,
) {
    match rider {
        baylee_cards_dsl::ZonePlayCastRider::None
        | baylee_cards_dsl::ZonePlayCastRider::ExileInsteadOfGraveyard
        | baylee_cards_dsl::ZonePlayCastRider::EntryFinality
        | baylee_cards_dsl::ZonePlayCastRider::LandsEnterTapped => {}
        baylee_cards_dsl::ZonePlayCastRider::GrantDeathExileAndGainLife(life) => {
            object
                .riders
                .push(crate::object::Rider::GrantDeathExileAndGainLife(life));
        }
        baylee_cards_dsl::ZonePlayCastRider::GrantLeaveExileReplacement => {
            object
                .riders
                .push(crate::object::Rider::GrantLeaveExileReplacement);
        }
    }
}

/// Applies a `ZonePlayCastRider` from playing a land via `ZonePlayGrant`
/// (*Serra Paragon*, *The Eighth Doctor*), preserving it across deferred
/// entries (shocklands, checklands, external entry replacements).
pub(crate) fn set_entry_zone_play_rider(
    state: &mut GameState,
    id: ObjectId,
    rider: baylee_cards_dsl::ZonePlayCastRider,
) {
    match rider {
        baylee_cards_dsl::ZonePlayCastRider::None
        | baylee_cards_dsl::ZonePlayCastRider::ExileInsteadOfGraveyard => {}
        baylee_cards_dsl::ZonePlayCastRider::EntryFinality => {
            put_entry_counters(state, id, CounterKind::Finality, 1);
        }
        baylee_cards_dsl::ZonePlayCastRider::LandsEnterTapped => {
            if let Some(entry) = state
                .entries
                .pending
                .iter_mut()
                .find(|entry| entry.object == id)
            {
                entry.tapped = true;
            } else {
                state.restore_tapped(id, true);
            }
        }
        baylee_cards_dsl::ZonePlayCastRider::GrantDeathExileAndGainLife(_)
        | baylee_cards_dsl::ZonePlayCastRider::GrantLeaveExileReplacement => {
            if let Some(entry) = state
                .entries
                .pending
                .iter_mut()
                .find(|entry| entry.object == id)
            {
                entry.zone_play_rider = rider;
            } else if state
                .object(id)
                .is_some_and(|object| object.zone == Zone::Battlefield)
                && let Some(object) = state.object_mut(id)
            {
                attach_zone_play_rider(object, rider);
            }
        }
    }
}
