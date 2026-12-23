//! The optional and combat-trick answers beta.6 testing found played badly:
//! a "may" taken whatever it did, a Camouflage never cast, a False Orders
//! re-block always declined, and Raging River's and Camouflage's piles split
//! by the order the engine listed them.
//!
//! Each answer reads only the view and the question, and is cheap: a pass
//! over the battlefield at most.

use baylee_cards_dsl::{
    AbilityDef, Condition, CostPart, Effect, KeywordSet, PlayerRel, ReplacementRule, StepKind,
};
use baylee_core::ids::{AbilityRef, ObjectId, PlayerId};
use baylee_core::types::TypeSet;
use baylee_view::{PlayerView, PublicObject, Step};

use crate::HeuristicAgent;
use crate::worth::{Aim, Origin};

fn has(o: &PublicObject, k: KeywordSet) -> bool {
    o.keywords & k.bits() != 0
}

fn untapped_creature(o: &PublicObject) -> bool {
    o.types.contains(TypeSet::CREATURE) && !o.status.contains(baylee_view::ObjectStatus::TAPPED)
}

fn power(o: &PublicObject) -> i64 {
    i64::from(o.power.unwrap_or(0)).max(0)
}

/// Whether `a` deals `b` enough damage in a fight between them to destroy it.
fn kills(a: &PublicObject, b: &PublicObject) -> bool {
    power(a) > 0
        && (has(a, KeywordSet::DEATHTOUCH) || power(a) >= crate::tactics::damage_to_finish(b))
        && !has(b, KeywordSet::INDESTRUCTIBLE)
}

/// What a creature is worth as a blocker, for splitting piles: its power
/// and toughness, untapped ones only (a tapped creature blocks nothing).
fn blocker_strength(o: &PublicObject) -> i64 {
    if !untapped_creature(o) {
        return 0;
    }
    1 + power(o) + i64::from(o.toughness.unwrap_or(0)).max(0)
}

/// Whether a spell condition's timing half is false now. Only the parts the
/// view answers for certain are read (whose turn, which step); anything
/// else is assumed to hold, as before, because the engine is the one that
/// knows.
fn closed(view: &PlayerView, condition: &Condition) -> bool {
    let me = baylee_client_core::decision::resource_player(view);
    match condition {
        Condition::MaxSpeed => view.seat(me).is_none_or(|seat| seat.speed != 4),
        Condition::YourTurn => !view.is_active(me),
        Condition::OpponentsTurn => view.is_active(me),
        Condition::DuringCombat => view.phase != baylee_view::Phase::Combat,
        Condition::DuringStep(step) => !during(view, *step),
        Condition::BeforeStep(step) => {
            turn_position(view.phase, view.step) >= baylee_engine::turn::position_of(*step)
        }
        Condition::ControlCount(filter, min) => {
            let agent = HeuristicAgent::new(crate::AIProfile::default());
            view.battlefield_of(me)
                .filter(|o| !o.status.is_phased_out())
                .filter(|o| {
                    agent.filter_matches(
                        filter,
                        view,
                        o,
                        baylee_cards_dsl::ZoneRef::Battlefield,
                        None,
                    ) != Some(false)
                })
                .count()
                < usize::from(*min)
        }
        Condition::BattlefieldCountAtMost(filter, max) => {
            let agent = HeuristicAgent::new(crate::AIProfile::default());
            view.battlefield
                .iter()
                .filter(|o| !o.status.is_phased_out())
                .filter(|o| {
                    agent.filter_matches(
                        filter,
                        view,
                        o,
                        baylee_cards_dsl::ZoneRef::Battlefield,
                        None,
                    ) == Some(true)
                })
                .count()
                > usize::from(*max)
        }
        Condition::All(parts) => parts.iter().any(|c| closed(view, c)),
        Condition::Any(parts) => parts.iter().all(|c| closed(view, c)),
        Condition::ControlYourCommander => !view
            .battlefield_of(me)
            .any(|o| !o.status.is_phased_out() && o.commander && o.owner == me),
        Condition::InCombatAfterBlockers => {
            view.phase != baylee_view::Phase::Combat
                || !matches!(
                    view.step,
                    Step::DeclareBlockers
                        | Step::CombatDamageFirst
                        | Step::CombatDamage
                        | Step::CombatEnd
                )
        }
        _ => false,
    }
}

fn during(view: &PlayerView, step: StepKind) -> bool {
    let now = view.step;
    match step {
        StepKind::Upkeep => now == Step::Upkeep,
        StepKind::Draw => now == Step::Draw,
        StepKind::CombatBegin => now == Step::CombatBegin,
        StepKind::DeclareAttackers => now == Step::DeclareAttackers,
        StepKind::DeclareBlockers => now == Step::DeclareBlockers,
        StepKind::CombatDamage => matches!(now, Step::CombatDamage | Step::CombatDamageFirst),
        StepKind::CombatEnd => now == Step::CombatEnd,
        StepKind::End => now == Step::End,
        StepKind::FirstMain => now == Step::Main && view.phase == baylee_view::Phase::FirstMain,
        StepKind::SecondMain | StepKind::PostcombatMain => {
            now == Step::Main && view.phase == baylee_view::Phase::SecondMain
        }
    }
}

const fn turn_position(phase: baylee_view::Phase, step: Step) -> u8 {
    match step {
        Step::Untap => 0,
        Step::Upkeep => 1,
        Step::Draw => 2,
        Step::Main => match phase {
            baylee_view::Phase::SecondMain | baylee_view::Phase::Ending => 10,
            baylee_view::Phase::Beginning
            | baylee_view::Phase::FirstMain
            | baylee_view::Phase::Combat => 3,
        },
        Step::CombatBegin => 4,
        Step::DeclareAttackers => 5,
        Step::DeclareBlockers => 6,
        Step::CombatDamageFirst => 7,
        Step::CombatDamage => 8,
        Step::CombatEnd => 9,
        Step::End => 11,
        Step::Cleanup => 12,
    }
}

/// Whether every spell ability of the card is held to a timing that is not
/// now (Camouflage outside its controller's declare attackers step, False
/// Orders outside the declare blockers step). Such a card is not a cast to
/// tap mana for: the engine will not take it, and the mana empties.
pub(crate) fn timing_closed(view: &PlayerView, spells: &[AbilityDef]) -> bool {
    let mut any = false;
    for ability in spells {
        if let AbilityDef::Spell { condition, .. } = ability {
            any = true;
            if !condition.as_ref().is_some_and(|c| closed(view, c)) {
                return false;
            }
        }
    }
    any
}

/// Camouflage ("this turn, instead of declaring blockers, each defending
/// player chooses any number of creatures they control and divides them
/// into a number of piles equal to the number of attacking creatures…"):
/// worth casting only once this seat is attacking, into an opponent who has
/// an untapped creature to block with. Then the blocks are made at random
/// and not chosen, which is what the attacker wants against a defender who
/// would block well.
pub(crate) fn camouflage_worth(view: &PlayerView, hostile: impl Fn(PlayerId) -> bool) -> bool {
    view.is_active(view.seat)
        && view.step == Step::DeclareAttackers
        && view.combat.attackers.iter().any(|a| {
            view.object(a.creature)
                .is_some_and(|o| o.controller == view.seat)
        })
        && view
            .battlefield
            .iter()
            .any(|o| hostile(o.controller) && untapped_creature(o))
}

/// Whether a spell is no cast to make now: held to a step or a turn that is
/// not now ([`timing_closed`]; the engine will not take the cast, and mana
/// tapped for it empties, CR 500.5), or Camouflage with nothing for it to
/// do ([`camouflage_worth`]).
pub(crate) fn not_now(
    view: &PlayerView,
    spells: &[AbilityDef],
    hostile: impl Fn(PlayerId) -> bool,
) -> bool {
    timing_closed(view, spells)
        || spells.iter().any(|a| {
            matches!(a, AbilityDef::Spell { effects, .. }
                if effects.iter().any(|e| matches!(e, Effect::BlockInPilesAtRandomThisTurn)))
        }) && !camouflage_worth(view, hostile)
}

/// The first "you may" among `effects`, looking inside sequences and
/// branches: what a yes would do.
// `Err` names a choice whose original resolution controller is not in the
// decision context. The deciding seat must not become the meaning of "you".
pub(crate) fn may_branch(effects: &[Effect]) -> Option<Result<&'static [Effect], ()>> {
    first_may(effects, offers_only_searches(effects))
}

/// [`may_branch`], reading a search another player is offered only where that
/// is the one thing the ability offers (`searches`): the context does not say
/// which of two questions is asked, and a yes to the search is none to the
/// other.
fn first_may(effects: &[Effect], searches: bool) -> Option<Result<&'static [Effect], ()>> {
    effects.iter().find_map(|effect| match effect {
        Effect::MayDo { effects }
        | Effect::MayDoOnceEachTurn { effects }
        | Effect::MayDoElse { then: effects, .. }
        | Effect::RepeatProcess {
            effects,
            optional: true,
            ..
        } => Some(Ok(*effects)),
        Effect::RepeatProcessFor {
            decider, effects, ..
        } => Some(if *decider == PlayerRel::You {
            Ok(*effects)
        } else {
            Err(())
        }),
        // "Its controller may search their library": the player who answers is
        // the one the search is for.
        Effect::MayDoFor { player, effects } if searches && searches_for(*player, effects) => {
            Some(Ok(*effects))
        }
        Effect::MayDoFor { .. } => Some(Err(())),
        // The cards of the price are chosen with the next question, its life
        // is weighed before ([`joint_life`]).
        Effect::PlayerMayPayTogether(price) => {
            Some(if price.player == baylee_cards_dsl::PlayerRel::You {
                Ok(price.paid)
            } else {
                Err(())
            })
        }
        other => {
            let (then, otherwise) = other.branches();
            first_may(then, searches).or_else(|| first_may(otherwise, searches))
        }
    })
}

/// How many cards "they may discard their hand. If they do, they draw seven
/// cards" gives the player who is asked.
fn new_hand(effects: &[Effect]) -> Option<u32> {
    effects.iter().find_map(|effect| match effect {
        Effect::AsPlayer {
            effects:
                [
                    Effect::MayDo {
                        effects:
                            [
                                Effect::DiscardHand {
                                    who: PlayerRel::You,
                                },
                                Effect::DrawCards {
                                    amount: baylee_cards_dsl::Amount::Fixed(cards),
                                },
                                ..,
                            ],
                    },
                ],
            ..
        } => Some(*cards),
        _ => None,
    })
}

/// Whether a new hand of `cards` is more than this seat holds and leaves it a
/// library. What a contract asks for is paid by who has already lost.
fn takes_new_hand(view: &PlayerView, cards: u32) -> bool {
    view.seat(view.seat)
        .is_some_and(|me| me.hand_count < cards && me.library_count > cards)
}

/// Whether every "you may" in `effects` is a search of a library.
fn offers_only_searches(effects: &[Effect]) -> bool {
    effects.iter().all(|effect| match effect {
        Effect::MayDo { effects } | Effect::MayDoFor { effects, .. } => matches!(
            effects,
            [Effect::SearchLibrary { .. } | Effect::SearchLibraryOf { .. }]
        ),
        Effect::MayDoOnceEachTurn { .. }
        | Effect::RepeatProcess { optional: true, .. }
        | Effect::RepeatProcessFor { .. } => false,
        other => {
            let (then, otherwise) = other.branches();
            offers_only_searches(then) && offers_only_searches(otherwise)
        }
    })
}

/// Whether `effects` are one search `player` makes of their own library.
fn searches_for(player: PlayerRel, effects: &[Effect]) -> bool {
    matches!(
        effects,
        [Effect::SearchLibraryOf { library, owner_searches: true, .. }] if *library == player
    )
}

/// The life a "you may" takes as part of a price of several parts
/// (`Effect::PlayerMayPayTogether`). Its cards are asked for with the next
/// question and may still be too dear there; the life goes with the yes.
fn joint_life(effects: &[Effect]) -> i32 {
    effects
        .iter()
        .find_map(|effect| match effect {
            Effect::PlayerMayPayTogether(price) => Some(
                price
                    .cost
                    .parts
                    .iter()
                    .map(|part| match part {
                        CostPart::PayLife(life) => i32::from(*life),
                        _ => 0,
                    })
                    .sum(),
            ),
            other => {
                let (then, otherwise) = other.branches();
                Some(joint_life(then).max(joint_life(otherwise))).filter(|life| *life > 0)
            }
        })
        .unwrap_or(0)
}

/// What a no does, where the card says "if you don't".
fn may_otherwise(effects: &[Effect]) -> Option<&'static [Effect]> {
    effects.iter().find_map(|effect| match effect {
        Effect::MayDoElse { otherwise, .. } => Some(*otherwise),
        other => {
            let (then, otherwise) = other.branches();
            may_otherwise(then).or_else(|| may_otherwise(otherwise))
        }
    })
}

/// Whether the ability `source` names is Island Sanctuary's "you may skip
/// that draw" replacement.
pub(crate) fn is_draw_skip(source: Option<AbilityRef>) -> bool {
    let Some(source) = source else {
        return false;
    };
    baylee_cards::by_index(source.card).is_some_and(|def| {
        matches!(
            def.abilities.get(source.index as usize),
            Some(AbilityDef::Replacement(
                ReplacementRule::MaySkipDrawStepDraw
                    | ReplacementRule::SkipDrawInstead { optional: true, .. }
            ))
        )
    })
}

/// "Choose land or nonland" of a draw replacement: a land while this seat has
/// none in hand and fewer than five in play. `None` for another question.
pub(crate) fn land_or_nonland(
    view: &PlayerView,
    object: ObjectId,
    options: &[baylee_engine::choice::CastModeDesc],
) -> Option<usize> {
    let card = view
        .battlefield
        .iter()
        .find(|o| o.id == object)?
        .card?
        .index;
    let asks = baylee_cards::by_index(card).is_some_and(|def| {
        def.abilities.iter().any(|ability| {
            matches!(
                ability,
                AbilityDef::Replacement(ReplacementRule::DrawInstead {
                    instead: baylee_cards_dsl::DrawInstead::RevealUntilKind { .. },
                    ..
                })
            )
        })
    });
    if !asks || options.len() != 2 {
        return None;
    }
    let is_land = |types: TypeSet| types.contains(TypeSet::LAND);
    let in_play = view
        .battlefield
        .iter()
        .filter(|o| o.controller == view.seat && is_land(o.types))
        .count();
    let in_hand = view.hand.iter().any(|o| is_land(o.types));
    Some(usize::from(in_hand || in_play >= 5))
}

/// Mandatory cards `effects` draw for this seat (`You` or `EachPlayer`).
pub(crate) fn self_draws(view: &PlayerView, effects: &[Effect], x: u32) -> u32 {
    let casts = view
        .seat(view.seat)
        .map_or(0, |s| s.commanders.iter().map(|c| c.casts).sum::<u32>());
    let count = |n: baylee_cards_dsl::Amount| -> u32 {
        let base = u32::try_from(crate::tactics::amount(n, x)).unwrap_or(0);
        if matches!(n, baylee_cards_dsl::Amount::XPlusCommanderCasts) {
            base.saturating_add(casts)
        } else {
            base
        }
    };
    effects.iter().fold(0u32, |sum, effect| {
        let added = match effect {
            Effect::DrawCards { amount }
            | Effect::DrawCardsFor {
                who: baylee_cards_dsl::PlayerRel::You | baylee_cards_dsl::PlayerRel::EachPlayer,
                amount,
            } => count(*amount),
            Effect::Sequence(inner) => self_draws(view, inner, x),
            _ => 0,
        };
        sum.saturating_add(added)
    })
}

/// Island Sanctuary: a card is worth more than the protection, unless the
/// seat's library cannot spare the draw or the creatures the restriction
/// would keep home (no flying, no islandwalk) threaten this seat's life:
/// their power is half of it or more.
pub(crate) fn skips_draw(view: &PlayerView, hostile: impl Fn(PlayerId) -> bool) -> bool {
    let Some(seat) = view.seat(view.seat) else {
        return false;
    };
    if seat.library_count <= 1 {
        return true;
    }
    let life = i64::from(seat.life);
    let ground: i64 = view
        .battlefield
        .iter()
        .filter(|o| {
            hostile(o.controller)
                && o.types.contains(TypeSet::CREATURE)
                && !has(o, KeywordSet::FLYING)
                && !has(o, KeywordSet::ISLANDWALK)
        })
        .map(power)
        .sum();
    ground > 0 && ground * 2 >= life
}

impl HeuristicAgent {
    /// Whether `value` is more than the X of the spell or ability that set
    /// this off, which is this seat's own.
    fn raises_x(
        &self,
        view: &PlayerView,
        id: ObjectId,
        value: baylee_cards_dsl::Amount,
        context: &baylee_engine::engine::DecisionContext<'_>,
    ) -> bool {
        let now = context
            .event_object
            .and_then(|id| view.object(id))
            .and_then(|spell| spell.chosen_x)
            .unwrap_or(0);
        self.count(view, Origin::of(view, id), value, Aim::Source, context.x)
            .is_some_and(|value| value > i64::from(now))
    }

    /// The answer to an offer known by what it is, before anybody looks at what
    /// the yes would do.
    fn known_offer(
        &self,
        view: &PlayerView,
        source: Option<AbilityRef>,
        context: &baylee_engine::engine::DecisionContext<'_>,
    ) -> Option<bool> {
        if is_draw_skip(source) {
            return Some(skips_draw(view, |seat| self.hostile(seat, view.seat)));
        }
        if let Some(then) = crate::worth::ask_players::offer(context.effects) {
            return Some(
                context
                    .source
                    .is_some_and(|source| self.joins(view, source, then, context.x)),
            );
        }
        // What unspent mana becomes: a color is asked about before colorless,
        // and pays for more.
        if source.is_some_and(|source| source.index == AbilityRef::UNSPENT_MANA) {
            return Some(true);
        }
        if let Some(cards) = new_hand(context.effects) {
            return Some(takes_new_hand(view, cards));
        }
        context
            .tokens_instead
            .map(|offer| crate::worth::better_instead(view, offer, 0))
    }

    /// A "you may" (`YesNoPrompt::MayDo`): the known prompts by what they
    /// are, the rest by what the yes would do on this board — declined when
    /// it costs this seat or decks its library, taken when it is free or
    /// helps, and taken when the measure cannot read it (a card this seat
    /// chose to play).
    pub(crate) fn may_do(
        &self,
        view: &PlayerView,
        source: Option<AbilityRef>,
        context: &baylee_engine::engine::DecisionContext<'_>,
    ) -> bool {
        let hostile = |seat| self.hostile(seat, view.seat);
        if let Some(taken) = self.known_offer(view, source, context) {
            return taken;
        }
        // As dear as life asked for by name (`YesNoPrompt::PayManaAndLife`).
        let life = joint_life(context.effects);
        if life > 0
            && view
                .seat(view.seat)
                .is_none_or(|seat| i64::from(seat.life) <= i64::from(life) + 5)
        {
            return false;
        }
        let then = match may_branch(context.effects) {
            Some(Ok(then)) => then,
            // A legal decline is safer than valuing another controller's
            // instructions as though the pending choosing player owned them.
            Some(Err(())) => return false,
            // Path to Exile's search has its question in the effect itself.
            None if context
                .effects
                .iter()
                .any(|effect| matches!(effect, Effect::OptionalBasicLandSearchFor { .. })) =>
            {
                return true;
            }
            None if !context.effects.is_empty() => context.effects,
            None => return true,
        };
        // A card out of the library costs nothing, and the search itself may
        // still find none.
        if matches!(
            then,
            [Effect::SearchLibraryOf {
                owner_searches: true,
                ..
            }]
        ) {
            return true;
        }
        // An unbounded, doubling contest cannot be valued as one effect:
        // always repeating eventually exceeds the numeric limits. Declining
        // also ends the contest legally after its first, still-valid flip.
        if then
            .iter()
            .any(|effect| matches!(effect, Effect::FlipCoinLifeExchangeRepeat { .. }))
        {
            return false;
        }
        let draws = self_draws(view, then, context.x);
        if draws > 0
            && view
                .seat(view.seat)
                .is_some_and(|s| s.library_count <= draws)
        {
            return false;
        }
        let Some(id) = context.source else {
            return true;
        };
        if matches!(then, [Effect::ExertSource]) {
            return self.exert_may_worth(view, Origin::of(view, id), context.effects, context.x);
        }
        if let Some(kind) = then.iter().find_map(|effect| match effect {
            Effect::MoveCounterToEvent { kind } => Some(*kind),
            _ => None,
        }) {
            return self.moves_counter_to_event(view, id, context.event_object, kind);
        }
        if let [Effect::EventXBecomes { value }] = then {
            return self.raises_x(view, id, *value, context);
        }
        if let Some(taken) = self.takes_control_exchange(view, then, id) {
            return taken;
        }
        // The resolving object's own target, when it has one: what "it" is
        // in the yes. For a triggered or activated ability on the stack,
        // `context.source` is the originating permanent (`res.source`), while
        // the chosen target rides on the top `StackItem::Ability` entry.
        let aim = view
            .object(id)
            .and_then(|o| o.targets.first())
            .or_else(|| {
                view.stack
                    .last()
                    .filter(|s| {
                        matches!(
                            s.stack_item,
                            Some(baylee_view::StackItem::Ability { source, .. }) if source == id
                        )
                    })
                    .and_then(|s| s.targets.first())
            })
            .and_then(|t| match t {
                baylee_core::ids::TargetRef::Object(r) => Some(r.object),
                baylee_core::ids::TargetRef::Player(_) => None,
            })
            .map_or(Aim::Source, Aim::Object);
        if let Some(worth) = self.effects_worth(view, Origin::of(view, id), then, aim, context.x) {
            let instead = may_otherwise(context.effects)
                .and_then(|no| self.effects_worth(view, Origin::of(view, id), no, aim, context.x));
            return worth >= instead.unwrap_or(0);
        }
        if self.aims_by_side()
            && let Aim::Object(target_id) = aim
            && let Some(target_obj) = view.object(target_id)
            && let Some(side) = baylee_engine::target_side::effects_side(then, context.x)
        {
            let target_is_hostile = hostile(target_obj.controller);
            return match side {
                baylee_core::types::TargetSide::Helpful => !target_is_hostile,
                baylee_core::types::TargetSide::Harmful => target_is_hostile,
            };
        }
        true
    }

    /// Graft's `Effect::MoveCounterToEvent` (`CR 702.58a`): never buff an
    /// opponent's entering creature (`+1/+1`), and keep a 1-remaining-toughness
    /// Graft creature alive unless the entering friendly creature carries
    /// stronger evasion/combat keywords.
    pub(crate) fn moves_counter_to_event(
        &self,
        view: &PlayerView,
        source: ObjectId,
        event_object: Option<ObjectId>,
        kind: baylee_cards_dsl::CounterKind,
    ) -> bool {
        let Some(entering) = event_object.and_then(|id| view.object(id)) else {
            return false;
        };
        let target_hostile = self.hostile(entering.controller, view.seat);
        if kind == baylee_cards_dsl::CounterKind::M1M1 {
            return target_hostile;
        }
        if target_hostile {
            return false;
        }
        let Some(src) = view.object(source) else {
            return true;
        };
        if !src.types.contains(baylee_core::types::TypeSet::CREATURE) {
            return true;
        }
        let rem_toughness = src
            .toughness
            .unwrap_or(0)
            .saturating_sub(i16::try_from(src.damage).unwrap_or(i16::MAX));
        if rem_toughness >= 2 {
            return true;
        }
        let premium = baylee_cards_dsl::KeywordSet::FLYING
            .union(baylee_cards_dsl::KeywordSet::DOUBLE_STRIKE)
            .union(baylee_cards_dsl::KeywordSet::TRAMPLE)
            .union(baylee_cards_dsl::KeywordSet::LIFELINK)
            .union(baylee_cards_dsl::KeywordSet::INFECT);
        entering.keywords & premium.bits() != 0 && src.keywords & premium.bits() == 0
    }

    /// `YesNoPrompt::Endure` (`CR 701.63a`): put `+1/+1` counters on `source`
    /// when it is an attacking-capable creature with combat/evasion keywords;
    /// otherwise create the separate `N/N` white Spirit body.
    pub(crate) fn endures_counters(&self, view: &PlayerView, source: Option<ObjectId>) -> bool {
        let Some(obj) = source.and_then(|id| view.object(id)) else {
            return false;
        };
        let cant_attack = baylee_cards_dsl::KeywordSet::DEFENDER
            .union(baylee_cards_dsl::KeywordSet::CANT_ATTACK)
            .bits();
        if self.hostile(obj.controller, view.seat)
            || !obj.types.contains(baylee_core::types::TypeSet::CREATURE)
            || obj.keywords & cant_attack != 0
        {
            return false;
        }
        let combat_kw = baylee_cards_dsl::KeywordSet::FLYING
            .union(baylee_cards_dsl::KeywordSet::DOUBLE_STRIKE)
            .union(baylee_cards_dsl::KeywordSet::FIRST_STRIKE)
            .union(baylee_cards_dsl::KeywordSet::TRAMPLE)
            .union(baylee_cards_dsl::KeywordSet::LIFELINK)
            .union(baylee_cards_dsl::KeywordSet::VIGILANCE)
            .union(baylee_cards_dsl::KeywordSet::MENACE)
            .union(baylee_cards_dsl::KeywordSet::HASTE)
            .union(baylee_cards_dsl::KeywordSet::UNBLOCKABLE);
        obj.keywords & combat_kw.bits() != 0
    }

    /// False Orders' re-block: the attacker `blocker` blocks, if any.
    ///
    /// A creature of this seat's side blocks what it kills and survives, or
    /// what it kills when that attacker is worth more than it. An
    /// opponent's creature (this seat attacked and cast it) is handed an
    /// attacker that kills it and survives and was blocked anyway, so no
    /// damage that was getting through is given up.
    pub(crate) fn reblock(
        &self,
        view: &PlayerView,
        blocker: ObjectId,
        options: &[ObjectId],
    ) -> Vec<ObjectId> {
        let Some(b) = view.object(blocker) else {
            return Vec::new();
        };
        let mine = !self.hostile(b.controller, view.seat);
        let blocked = |a: ObjectId| {
            view.combat
                .attackers
                .iter()
                .any(|v| v.creature == a && v.blocked)
        };
        let mut best: Option<(i64, ObjectId)> = None;
        for &id in options {
            let Some(a) = view.object(id) else { continue };
            let score = if mine {
                if kills(b, a) && !kills(a, b) {
                    1000 + power(a)
                } else if kills(b, a) && power(a) > power(b) {
                    power(a) - power(b)
                } else {
                    continue;
                }
            } else if kills(a, b) && !kills(b, a) && blocked(id) {
                1000 + power(b)
            } else {
                continue;
            };
            if best.is_none_or(|(s, _)| score > s) {
                best = Some((score, id));
            }
        }
        best.map_or_default(|(_, id)| vec![id])
    }
}

/// Raging River's label, answered by the attacking seat: the pile that
/// stops `attacker` the least. A pile scores what its untapped creatures
/// could do to the attacker — a creature that kills it most, then one that
/// survives it — and the lesser score is the side to name; ties go to the
/// pile with less power.
pub(crate) fn river_label(view: &PlayerView, piles: &[Vec<ObjectId>], attacker: ObjectId) -> usize {
    let a = view.object(attacker);
    let threat = |pile: &Vec<ObjectId>| -> (i64, i64) {
        let mut score = 0;
        let mut total = 0;
        for o in pile.iter().filter_map(|&id| view.object(id)) {
            total += power(o);
            if !untapped_creature(o) {
                continue;
            }
            score += 1;
            if let Some(a) = a {
                if kills(o, a) {
                    score += 4;
                }
                if !kills(a, o) {
                    score += 2;
                }
            }
        }
        (score, total)
    };
    (0..piles.len())
        .min_by_key(|&i| (threat(&piles[i]), i))
        .unwrap_or(0)
}

/// Raging River's left pile, chosen by a defending seat. The attacker
/// names the weaker side for each creature, so the best the defender can do
/// is two sides as even as possible: strongest first, each to the side
/// with less in it so far.
pub(crate) fn left_pile(view: &PlayerView, options: &[ObjectId], max: u8) -> Vec<ObjectId> {
    let mut ranked: Vec<(i64, ObjectId)> = options
        .iter()
        .map(|&id| (view.object(id).map_or(0, blocker_strength), id))
        .collect();
    ranked.sort_by_key(|&(s, id)| (std::cmp::Reverse(s), id));
    let (mut left, mut right) = (0i64, 0i64);
    let mut chosen = Vec::new();
    for (strength, id) in ranked {
        if left <= right && chosen.len() < usize::from(max) {
            left += strength;
            chosen.push(id);
        } else {
            right += strength;
        }
    }
    chosen
}

/// One of Camouflage's piles, chosen by a defending seat. The piles go to
/// the attackers at random, so the blockers are dealt round-robin by
/// strength over the piles still to fill: each pile gets one of the best
/// that are left, and no pile is all of them.
pub(crate) fn camouflage_pile(
    view: &PlayerView,
    options: &[ObjectId],
    pile: u8,
    of: u8,
    max: u8,
) -> Vec<ObjectId> {
    let left = usize::from(of.saturating_sub(pile).saturating_add(1).max(1));
    let mut ranked: Vec<(i64, ObjectId)> = options
        .iter()
        .map(|&id| (view.object(id).map_or(0, blocker_strength), id))
        .collect();
    ranked.sort_by_key(|&(s, id)| (std::cmp::Reverse(s), id));
    ranked
        .into_iter()
        .step_by(left)
        .take(usize::from(max))
        .map(|(_, id)| id)
        .collect()
}
