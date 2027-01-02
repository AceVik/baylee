//! Target and choice options: the players, objects and stack items a spec may point at.

mod players;

pub(crate) use players::{asks_for_one_player, names_only_players, player_test_holds};
pub use players::{
    first_target_players, target_player_options, target_player_options_from, targeted_players,
};

use super::protection::{protected_from_object, untargetable_by_source_with};
use super::{
    defending_player_of, live_context, matches_for_x, matches_with_context, players,
    protected_from, target_domain, target_pair, untargetable_by,
};
use crate::object::{GameObject, ObjectKind};
use crate::state::GameState;
use crate::text_changes::RuleContext;
use crate::zone::ZoneLocation;
use baylee_cards_dsl::{Filter, PlayerRel, TargetSpec};
use baylee_core::ids::{ObjectId, PlayerId};

/// The independently testable part of "target [permanent] defending player controls".
pub(crate) fn defenders_target_filter(spec: TargetSpec) -> Option<&'static Filter> {
    match spec {
        TargetSpec::Object(Filter::ControlledByDefendingPlayer) => Some(&Filter::Any),
        TargetSpec::Object(Filter::And(
            [other, Filter::ControlledByDefendingPlayer]
            | [Filter::ControlledByDefendingPlayer, other],
        )) => Some(other),
        _ => None,
    }
}

/// If the same incarnation is assigned a different defender, its trigger
/// follows the new assignment. Otherwise the seat bound when stacked survives.
fn updated_attack_target(
    state: &GameState,
    obj: &GameObject,
    spec: TargetSpec,
) -> Option<TargetSpec> {
    let TargetSpec::ObjectControlledBy(_, _) = spec else {
        return None;
    };
    if obj.target_req()?.spec != spec {
        return None;
    }
    let loc = obj.ability?;
    let original = crate::object::ability_target_req(
        obj.own_abilities.as_ref()?,
        loc.index,
        obj.announced_modes(),
    )?;
    let filter = defenders_target_filter(original.spec)?;
    let attacker = obj.event_object?;
    let version = obj.riders.iter().find_map(|rider| match rider {
        crate::object::Rider::EventObjectIdentity(version, _) => Some(*version),
        _ => None,
    })?;
    let player = crate::combat::defending_player_for_incarnation(
        state,
        baylee_core::ids::DamageSourceRef {
            object: attacker,
            version,
        },
    )?;
    Some(TargetSpec::ObjectControlledBy(filter, player))
}

/// The graveyard cards a `CardInGraveyard` spec may point at.
///
/// Legality is enumerated *before* any resolution exists, so the two context
/// relations have no answer here and an empty list is the honest one — this
/// is the **only** caller allowed to read [`players`]' `None` as "nobody".
/// [`players`] has four callers in all and the other three
/// (`resolve::players_of` and two in `team_tests`) `expect` a relation the
/// state can answer.
///
/// `Chosen` is the exception, and it is not a context relation here: it is
/// "from a single graveyard" (Unlicensed Hearse), and the graveyard is chosen
/// as part of choosing the targets. So every graveyard is enumerated — what
/// the offer counts, and what CR 608.2b re-checks a target against — and
/// `start_activation` narrows the list to the graveyard its player named.
fn graveyard_options(
    filter: &Filter,
    rel: PlayerRel,
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
) -> Vec<ObjectId> {
    let rel = if rel == PlayerRel::Chosen {
        PlayerRel::EachPlayer
    } else {
        rel
    };
    let seats = if rel == PlayerRel::DefendingPlayer {
        defending_player_of(state, context.source, you)
            .into_iter()
            .collect()
    } else {
        let Some(seats) = players(rel, state, you) else {
            return Vec::new();
        };
        seats
    };
    let mut out = Vec::new();
    for player in seats {
        out.extend(
            state
                .zones
                .list(ZoneLocation::Graveyard(player))
                .iter()
                .filter(|id| {
                    state
                        .object(**id)
                        .is_some_and(|o| matches_with_context(filter, state, o, you, context))
                })
                .copied(),
        );
    }
    out
}

/// The object half of "any target" (CR 115.4): every creature, planeswalker
/// and battle on the battlefield.
///
/// Filtering by type rather than by a `Filter` is deliberate — the printed
/// words are a fixed list the rules maintain, not a card's own predicate.
fn any_target_objects(state: &GameState) -> Vec<ObjectId> {
    state
        .battlefield_view()
        .iter()
        .filter(|id| {
            state.object(**id).is_some_and(|o| {
                let types = o.characteristics().types;
                types.contains(baylee_core::types::TypeSet::CREATURE)
                    || types.contains(baylee_core::types::TypeSet::PLANESWALKER)
                    || types.contains(baylee_core::types::TypeSet::BATTLE)
            })
        })
        .copied()
        .collect()
}

fn named_graveyard_options(
    filter: &'static Filter,
    player: PlayerId,
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
) -> Vec<ObjectId> {
    if state.has_left(player) {
        return Vec::new();
    }
    state
        .zones
        .list(ZoneLocation::Graveyard(player))
        .iter()
        .copied()
        .filter(|id| {
            state
                .object(*id)
                .is_some_and(|object| matches_with_context(filter, state, object, you, context))
        })
        .collect()
}

/// [`TargetSpec::CardInGraveyardBelowValue`]'s options: the graveyard cards
/// matching `filter` whose mana value is less than `limit`.
fn graveyard_options_below(
    filter: &'static baylee_cards_dsl::Filter,
    rel: baylee_cards_dsl::PlayerRel,
    limit: u32,
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
) -> Vec<ObjectId> {
    graveyard_options(filter, rel, state, you, context)
        .into_iter()
        .filter(|id| {
            state
                .object(*id)
                .is_some_and(|o| o.characteristics().mana_value() < limit)
        })
        .collect()
}

/// The object options of the specs that are about one player's permanents.
fn objects_of_a_player(
    spec: &TargetSpec,
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
) -> Vec<ObjectId> {
    match *spec {
        // The object half of "target opponent or [filter]"; the opponents
        // come from `target_player_options`, offered beside it.
        TargetSpec::OpponentOrObject(filter) | TargetSpec::PlayerOrObject(filter) => {
            choice_options_with_context(&TargetSpec::Object(filter), state, you, context)
        }
        TargetSpec::ObjectControlledBy(filter, player) => state
            .battlefield_seen()
            .filter(|&id| {
                state.object(id).is_some_and(|object| {
                    object.controller == player
                        && matches_with_context(filter, state, object, you, context)
                })
            })
            .collect(),
        // Unbound, "that player" is nobody yet: the engine asks these only
        // after binding them to `ObjectControlledBy`.
        _ => Vec::new(),
    }
}

/// [`TargetSpec::ObjectOfEachOpponent`]'s options: every opponent's at once,
/// which each question narrows to one (`Engine::ask_next_opponent`).
fn opponents_objects(
    filter: &'static baylee_cards_dsl::Filter,
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
) -> Vec<ObjectId> {
    let mut all = choice_options_with_context(&TargetSpec::Object(filter), state, you, context);
    all.retain(|id| {
        state
            .object(*id)
            .is_some_and(|o| state.is_opponent(o.controller, you))
    });
    all
}

/// Target options before announcing X (`None`) or with the announced value.
/// The widened enumeration still enforces protection and targeting rules.
pub(crate) fn target_options_with_x(
    spec: &TargetSpec,
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
    x: Option<u32>,
) -> Vec<ObjectId> {
    target_options_with_x_kind(spec, state, you, context, x, None)
}

fn target_options_with_x_kind(
    spec: &TargetSpec,
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
    x: Option<u32>,
    is_spell: Option<bool>,
) -> Vec<ObjectId> {
    let Some((widened, filter)) = crate::casting::x_bounded(*spec) else {
        return target_options_with_kind(spec, state, you, context, is_spell);
    };
    let mut options = target_options_with_kind(&widened, state, you, context, is_spell);
    options.retain(|id| {
        state
            .object(*id)
            .is_some_and(|obj| matches_for_x(filter, state, obj, you, context, x))
    });
    options
}

/// Enumerate one instance using the complete selected targeting domain.
#[doc(hidden)]
pub fn target_options_in_domain(
    spec: &TargetSpec,
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
    x: Option<u32>,
    wall_only: bool,
) -> Vec<ObjectId> {
    let mut options = target_options_with_x(spec, state, you, context, x);
    target_domain::retain(state, &mut options, wall_only);
    options
}

/// Legal target options for a [`TargetSpec`] (empty = cannot be chosen).
#[must_use]
pub fn target_options(
    spec: &TargetSpec,
    state: &GameState,
    you: PlayerId,
    this: ObjectId,
) -> Vec<ObjectId> {
    target_options_with_context(spec, state, you, live_context(state, this))
}

/// Legal target options using frozen ability text or a grant's original words.
#[must_use]
pub fn target_options_with_context(
    spec: &TargetSpec,
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
) -> Vec<ObjectId> {
    target_options_with_kind(spec, state, you, context, None)
}

fn target_options_with_kind(
    spec: &TargetSpec,
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
    is_spell: Option<bool>,
) -> Vec<ObjectId> {
    let this = context.source;
    // Protection (CR 702.16b) keeps out matching sources, and so does a
    // printed "can't be the target of" sentence; hexproof and shroud
    // (CR 702.11b/702.18b) keep out whole classes of chooser.
    let src_obj = state.object(this);
    let mut options = choice_options_with_context(spec, state, you, context)
        .into_iter()
        .filter(|id| {
            !protected_from(state, *id, this)
                && !src_obj.is_some_and(|src| {
                    let spell = is_spell.unwrap_or(
                        src.zone == crate::zone::Zone::Stack
                            && src.kind != ObjectKind::AbilityOnStack,
                    );
                    untargetable_by_source_with(state, *id, you, src, spell)
                })
                && !untargetable_by(state, *id, you)
        })
        .collect();
    target_pair::retain_partners(state, spec, context, &mut options);
    options
}

/// Targeting with the characteristics of the chosen face and casting form.
#[doc(hidden)]
pub fn spell_target_options_for(
    spec: &TargetSpec,
    state: &GameState,
    you: PlayerId,
    source: ObjectId,
    face: Option<(&baylee_cards_dsl::CardDef, usize)>,
    form: Option<crate::casting::SpellForm>,
    wall_only: bool,
) -> Vec<ObjectId> {
    spell_target_options_relative(spec, state, you, source, face, form, wall_only, None)
}

/// [`spell_target_options_for`] for a second instance of "target" whose
/// requirement names the first (`Filter::Reference` and its family, CR
/// 601.2c chooses them in order): `reference` is the first target.
#[allow(clippy::too_many_arguments)] // the face, the form and the domain are each the caller's
#[doc(hidden)]
pub fn spell_target_options_relative(
    spec: &TargetSpec,
    state: &GameState,
    you: PlayerId,
    source: ObjectId,
    face: Option<(&baylee_cards_dsl::CardDef, usize)>,
    form: Option<crate::casting::SpellForm>,
    wall_only: bool,
    reference: Option<ObjectId>,
) -> Vec<ObjectId> {
    let Some(original) = state.object(source) else {
        return Vec::new();
    };
    let mut spell = original.clone();
    if let Some((def, face)) = face {
        let Some(printed) = def.faces.get(face) else {
            return Vec::new();
        };
        let name = state.names.find(printed.name).unwrap_or(original.base.name);
        spell.base =
            std::sync::Arc::new(crate::object::Characteristics::from_face(def, face, name));
        spell.cache.clear();
        spell.face_index = u8::try_from(face).unwrap_or(0);
    }
    if let Some(form) = form {
        spell = form.project(&spell);
    }
    spell.zone = crate::zone::Zone::Stack;
    spell.kind = ObjectKind::Spell;
    spell.controller = you;
    spell.cache.clear();
    let projected = crate::layers::recompute(state, &spell);
    spell.base = std::sync::Arc::new(projected.characteristics);
    spell.controller = projected.controller;
    let mut context = live_context(state, source);
    context.reference = reference;
    let mut options = choice_options_with_context(spec, state, you, context)
        .into_iter()
        .filter(|id| {
            // CR 601.2a + CR 601.2c + CR 115.5: the proposed spell is already
            // on the stack when targets are chosen (so no longer in its origin
            // zone), and a spell on the stack is never a legal target for itself.
            *id != source
                && !protected_from_object(state, *id, &spell)
                && !untargetable_by_source_with(state, *id, you, &spell, true)
                && aura_target_permitted(state, &spell, *id)
                && !untargetable_by(state, *id, you)
        })
        .collect();
    target_domain::retain(state, &mut options, wall_only);
    target_pair::retain_partners(state, spec, context, &mut options);
    options
}

fn aura_target_permitted(state: &GameState, spell: &GameObject, host: ObjectId) -> bool {
    spell.kind != ObjectKind::Spell
        || !spell
            .characteristics()
            .subtypes
            .contains(baylee_core::generated::subtypes::enchantment::AURA)
        || crate::permanent_guards::permits_new_enchantment(state, host, spell.id)
}

/// The objects `spec` describes, for a choice that does **not** target.
///
/// "Unless that object or player is identified by the word 'target' in the
/// text of that spell or ability, or the rule for that keyword ability,
/// it's not a target" (CR 115.10a). Protection, hexproof and shroud are
/// all about being targeted, so they keep nothing off this list: a Clone
/// may enter as a copy of a creature with shroud, since entering as a copy
/// is how it enters (CR 707.5) and not an ability that targets. The same
/// enumeration as [`target_options`], without its last filter.
#[must_use]
pub fn choice_options(
    spec: &TargetSpec,
    state: &GameState,
    you: PlayerId,
    this: ObjectId,
) -> Vec<ObjectId> {
    choice_options_with_context(spec, state, you, live_context(state, this))
}

/// Spells on the stack and permanents on the battlefield matching `filter`.
/// Abilities on the stack belong to neither zone-specific object category.
fn stack_or_battlefield_options(
    filter: &Filter,
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
) -> Vec<ObjectId> {
    let spells = state.zones.list(ZoneLocation::Stack).iter().filter(|id| {
        state
            .object(**id)
            .is_some_and(|o| o.kind == ObjectKind::Spell)
    });
    let mut out: Vec<ObjectId> = spells
        .chain(state.battlefield_view().iter())
        .filter(|id| {
            state
                .object(**id)
                .is_some_and(|o| matches_with_context(filter, state, o, you, context))
        })
        .copied()
        .collect();
    out.sort();
    out.dedup();
    out
}

/// What `filter` takes of the objects on the stack whose kind `takes` names.
fn on_the_stack(
    filter: &Filter,
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
    takes: impl Fn(ObjectKind) -> bool,
) -> Vec<ObjectId> {
    state
        .zones
        .list(ZoneLocation::Stack)
        .iter()
        .filter(|id| {
            state.object(**id).is_some_and(|o| {
                takes(o.kind) && matches_with_context(filter, state, o, you, context)
            })
        })
        .copied()
        .collect()
}

/// The permanents and the suspended cards `filter` takes. A card exiled face
/// down shows no suspend, and is none (CR 702.62b).
fn permanent_or_suspended_options(
    filter: &Filter,
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
) -> Vec<ObjectId> {
    let exiled = (0..state.players.len())
        .flat_map(|seat| {
            state
                .zones
                .list(ZoneLocation::Exile(PlayerId::new(seat as u8)))
        })
        .filter(|id| state.object(**id).is_some_and(|o| state.is_suspended(o)));
    let mut out: Vec<ObjectId> = state
        .battlefield_view()
        .iter()
        .chain(exiled)
        .copied()
        .filter(|id| {
            state
                .object(*id)
                .is_some_and(|o| matches_with_context(filter, state, o, you, context))
        })
        .collect();
    out.sort();
    out
}

/// [`choice_options`] with frozen ability text or a grant's original words.
#[must_use]
pub fn choice_options_with_context(
    spec: &TargetSpec,
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
) -> Vec<ObjectId> {
    let this = context.source;
    let mut options = match spec {
        TargetSpec::Object(filter) => state
            .battlefield_seen()
            .filter(|&id| {
                state
                    .object(id)
                    .is_some_and(|o| matches_with_context(filter, state, o, you, context))
            })
            .collect(),
        TargetSpec::ObjectOfEachOpponent(filter) => opponents_objects(filter, state, you, context),
        TargetSpec::OpponentOrObject(_)
        | TargetSpec::PlayerOrObject(_)
        | TargetSpec::ObjectControlledBy(..)
        | TargetSpec::ObjectOfFirstTargetsPlayer(_)
        | TargetSpec::ObjectOfEventPlayer(_) => objects_of_a_player(spec, state, you, context),
        // Uncounterable spells are targets like any other (#243): it is the
        // counter that asks, as it resolves (`GameObject::can_be_countered`).
        TargetSpec::Spell(filter) => on_the_stack(filter, state, you, context, |kind| {
            kind == ObjectKind::Spell
        }),
        TargetSpec::CardInGraveyard(filter, rel) => {
            graveyard_options(filter, *rel, state, you, context)
        }
        TargetSpec::ObjectOrCardInAnyGraveyard(filter) => {
            let mut out = graveyard_options(filter, PlayerRel::EachPlayer, state, you, context);
            out.extend(state.battlefield_view().iter().copied().filter(|id| {
                state
                    .object(*id)
                    .is_some_and(|o| matches_with_context(filter, state, o, you, context))
            }));
            out.sort();
            out.dedup();
            out
        }
        TargetSpec::PermanentOrSuspended(filter) => {
            permanent_or_suspended_options(filter, state, you, context)
        }
        TargetSpec::CardInFirstTargetsGraveyard(_) | TargetSpec::CardInGraveyardBelowEvent(..) => {
            Vec::new()
        }
        TargetSpec::CardInPlayersGraveyard(filter, player) => {
            named_graveyard_options(filter, *player, state, you, context)
        }
        TargetSpec::CardInGraveyardBelowValue(filter, rel, limit) => {
            graveyard_options_below(filter, *rel, *limit, state, you, context)
        }
        // "Target spell or permanent" (Venser, Shaper Savant; the laces):
        // the spells on the stack and the permanents on the battlefield, and
        // nothing else the stack holds. An activated or triggered ability
        // there is neither: abilities on the stack "aren't spells"
        // (CR 113.9), and a permanent is a card or token on the battlefield
        // (CR 110.1). Offering them put each Venser trigger on the menu of
        // the next one stacked over it: in l29 game 1930 thirty token
        // Vensers were asked over a menu that grew by one a question.
        TargetSpec::StackOrBattlefield(filter) => {
            stack_or_battlefield_options(filter, state, you, context)
        }
        TargetSpec::ThisObject => vec![this],
        TargetSpec::AbilityOnStack(filter) => on_the_stack(filter, state, you, context, |kind| {
            kind == ObjectKind::AbilityOnStack
        }),
        TargetSpec::SpellOrAbility(filter) => on_the_stack(filter, state, you, context, |kind| {
            matches!(kind, ObjectKind::Spell | ObjectKind::AbilityOnStack)
        }),
        // "Any target" (CR 115.4) is a creature, a planeswalker, a battle
        // or a player. Only the object half is enumerated here; the players
        // come from `target_player_options`, and the two lists are offered
        // as one choice.
        TargetSpec::AnyTarget => any_target_objects(state),
        // EventObject is implicit (no player choice); player targeting
        // resolves via ChoosePlayer in the casting wizard.
        TargetSpec::EventObject
        | TargetSpec::Player(_)
        | TargetSpec::AnyPlayer
        | TargetSpec::AnyOpponent
        | TargetSpec::PlayerWhoAttackedThisTurn
        | TargetSpec::ActiveOpponent
        | TargetSpec::AnyTeammate
        | TargetSpec::PlayerWho(_)
        | TargetSpec::OpponentWithMoreThanActivePlayer(_)
        | TargetSpec::OpponentWithMoreThanPlayer(..) => vec![],
    };
    if state.limits_range() {
        options.retain(|&id| state.object_in_range(you, id));
    }
    options
}

/// What a spell or ability on the stack may legally target under `spec` now:
/// the objects and the players.
///
/// It is the enumeration that offered the targets in the first place,
/// [`target_options`] and [`target_player_options`], asked with the same
/// `(you, this)` the cast wizard passes: the object's controller, and the
/// object itself or, for an ability, its source. CR 608.2b's re-check
/// (`Engine::instance_legality`) and a change of targets (CR 115.7,
/// `resolve::retarget`) both ask it, so what one of them calls legal the
/// other does too.
///
/// The object itself is never among them (CR 115.5).
#[must_use]
pub fn stack_target_options(
    state: &GameState,
    obj: &GameObject,
    spec: &TargetSpec,
) -> (Vec<ObjectId>, Vec<PlayerId>) {
    stack_target_options_relative(state, obj, spec, None)
}

/// [`stack_target_options`] for a second instance of "target" whose
/// requirement names the first: `reference` is the first target.
#[must_use]
pub fn stack_target_options_relative(
    state: &GameState,
    obj: &GameObject,
    spec: &TargetSpec,
    reference: Option<baylee_core::ids::DamageSourceRef>,
) -> (Vec<ObjectId>, Vec<PlayerId>) {
    stack_target_options_impl(state, obj, spec, reference, false)
}

/// Candidate replacement targets, before joint restrictions are checked against
/// the complete prospective target list by the retarget continuation.
#[doc(hidden)]
pub fn stack_retarget_options(
    state: &GameState,
    obj: &GameObject,
    spec: &TargetSpec,
) -> (Vec<ObjectId>, Vec<PlayerId>) {
    stack_target_options_impl(state, obj, spec, None, true)
}

/// The number a trigger's event had, for a target measured by it: "with mana
/// value X or less, where X is the amount of damage" (CR 603.3d, 608.2b).
// COMPAT(rules_revision 10): below it such a target was measured by 0.
pub(crate) fn event_number_for_targets(state: &GameState, number: Option<u32>) -> Option<u32> {
    number.filter(|_| state.rules_revision >= 10)
}

/// The mana value of the object a trigger is about, for a target measured by
/// it: "return up to one target creature with lesser mana value". A death and
/// a cast froze it; what merely entered is asked as it is.
// COMPAT(rules_revision 10): below it such a target was measured by 0.
pub(crate) fn event_value_for_targets(
    state: &GameState,
    frozen: Option<u32>,
    about: Option<ObjectId>,
) -> Option<u32> {
    frozen.or_else(|| {
        let about = about.filter(|_| state.rules_revision >= 10)?;
        Some(
            state
                .object_or_departed(about)?
                .characteristics()
                .mana_value(),
        )
    })
}

fn stack_target_options_impl(
    state: &GameState,
    obj: &GameObject,
    spec: &TargetSpec,
    reference: Option<baylee_core::ids::DamageSourceRef>,
    retargeting: bool,
) -> (Vec<ObjectId>, Vec<PlayerId>) {
    let updated = updated_attack_target(state, obj, *spec);
    let spec = updated.as_ref().unwrap_or(spec);
    let you = obj.controller;
    let this = if obj.kind == ObjectKind::AbilityOnStack {
        obj.ability.map_or(obj.id, |loc| loc.source)
    } else {
        obj.id
    };
    let event_mana_value = obj.riders.iter().find_map(|rider| match rider {
        crate::object::Rider::EventManaValue(mv) => Some(*mv),
        _ => None,
    });
    let context = RuleContext {
        source: this,
        text: live_context(state, obj.id).text,
        resolved_name: None,
        resolved_subtype: None,
        reference: reference
            .map(|reference| reference.object)
            .or(obj.event_object),
        event_mana_value: event_value_for_targets(state, event_mana_value, obj.event_object),
        event_amount: event_number_for_targets(
            state,
            obj.riders.iter().find_map(|rider| match rider {
                crate::object::Rider::EventAmount(number) => Some(*number),
                _ => None,
            }),
        ),
    };
    let is_spell = obj.kind != ObjectKind::AbilityOnStack;
    let mut objects = target_pair::stack_options(state, obj, spec, context, reference, retargeting)
        .unwrap_or_else(|| {
            target_options_with_x_kind(spec, state, you, context, Some(obj.x_value), Some(is_spell))
        });
    target_domain::retain(state, &mut objects, target_domain::stack_walls(obj));
    if state.limits_range() {
        objects.retain(|&id| state.object_in_range(you, id));
    }
    objects.retain(|id| *id != obj.id && aura_target_permitted(state, obj, *id));
    (
        objects,
        players::player_options_of(
            state,
            spec,
            you,
            context,
            state.recorded_ability_source(obj.id),
        ),
    )
}

/// The controller (on the battlefield or stack) or zone owner (in any other
/// zone) that groups objects under [`baylee_cards_dsl::TargetConstraint::SameController`].
#[must_use]
pub fn same_controller_group(state: &GameState, id: ObjectId) -> Option<PlayerId> {
    let obj = state.object(id)?;
    if matches!(
        obj.zone,
        crate::zone::Zone::Battlefield | crate::zone::Zone::Stack
    ) {
        Some(obj.controller)
    } else {
        obj.zone_owner.or(Some(obj.owner))
    }
}

/// Distinct players who have at least `min.max(1)` candidate objects in
/// `options`, sorted in deterministic [`PlayerId`] order.
#[must_use]
pub fn eligible_same_controller_groups(
    state: &GameState,
    options: &[ObjectId],
    min: u32,
) -> Vec<PlayerId> {
    let threshold = usize::try_from(min.max(1)).unwrap_or(usize::MAX);
    let mut counts: smallvec::SmallVec<[(PlayerId, usize); 4]> = smallvec::SmallVec::new();
    for &id in options {
        let Some(p) = same_controller_group(state, id) else {
            continue;
        };
        if let Some((_, c)) = counts.iter_mut().find(|(q, _)| *q == p) {
            *c += 1;
        } else {
            counts.push((p, 1));
        }
    }
    counts.sort_unstable_by_key(|(p, _)| *p);
    counts
        .into_iter()
        .filter_map(|(p, c)| (c >= threshold).then_some(p))
        .collect()
}

/// Living players in turn order starting with the active player (CR 101.4).
#[must_use]
pub fn living_players_in_turn_order(state: &GameState) -> Vec<PlayerId> {
    let seats = state.players.len();
    (0..seats)
        .map(|step| state.apnap_player(step))
        .filter(|p| !state.has_left(*p))
        .collect()
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum FilterPlayerScope {
    All,
    OpponentsOnly,
    NotYou,
    YouOnly,
}

fn filter_player_scope(filter: &Filter) -> FilterPlayerScope {
    use baylee_cards_dsl::PlayerRel;
    match filter {
        Filter::ControlledByOpponent
        | Filter::OwnedBy(PlayerRel::Opponent | PlayerRel::EachOpponent)
        | Filter::ControlledBy(PlayerRel::Opponent | PlayerRel::EachOpponent) => {
            FilterPlayerScope::OpponentsOnly
        }
        Filter::ControlledByYou
        | Filter::OwnedByYou
        | Filter::OwnedBy(PlayerRel::You)
        | Filter::ControlledBy(PlayerRel::You) => FilterPlayerScope::YouOnly,
        Filter::Not(inner)
            if matches!(
                **inner,
                Filter::ControlledByYou
                    | Filter::OwnedByYou
                    | Filter::OwnedBy(PlayerRel::You)
                    | Filter::ControlledBy(PlayerRel::You)
            ) =>
        {
            FilterPlayerScope::NotYou
        }
        Filter::And(parts) => {
            for part in *parts {
                let scope = filter_player_scope(part);
                if scope != FilterPlayerScope::All {
                    return scope;
                }
            }
            FilterPlayerScope::All
        }
        _ => FilterPlayerScope::All,
    }
}

/// Whether the targets of `req` are announced one player after another, up to
/// one of what each has ("for each opponent, up to one target permanent that
/// player controls").
///
/// `COMPAT(rules_revision 6)`: below it a spell or an activated ability with
/// [`TargetSpec::ObjectOfEachOpponent`] asked once over every opponent's
/// permanents together, and took several of one opponent's.
#[must_use]
pub fn asks_player_by_player(state: &GameState, req: &baylee_cards_dsl::TargetReq) -> bool {
    req.constraint() == Some(baylee_cards_dsl::TargetConstraint::OnePerPlayer)
        || (state.rules_revision >= 6 && matches!(req.spec, TargetSpec::ObjectOfEachOpponent(_)))
}

/// Turn-ordered players that [`baylee_cards_dsl::TargetConstraint::OnePerPlayer`]
/// iterates for `spec` under `you`.
#[must_use]
pub fn one_per_player_seats(state: &GameState, spec: &TargetSpec, you: PlayerId) -> Vec<PlayerId> {
    let mut living = living_players_in_turn_order(state);
    if let Some(scope) = state.scope(you) {
        living.retain(|&p| scope.contains(p));
    }
    match *spec {
        TargetSpec::ObjectOfEachOpponent(_) => {
            living.retain(|&p| state.is_opponent(p, you));
            living
        }
        TargetSpec::CardInGraveyard(_, rel)
        | TargetSpec::CardInGraveyardBelowEvent(_, rel)
        | TargetSpec::CardInGraveyardBelowValue(_, rel, _) => {
            if let Some(allowed) = super::players(rel, state, you) {
                living.retain(|p| allowed.contains(p));
            }
            living
        }
        TargetSpec::ObjectControlledBy(_, owner) | TargetSpec::CardInPlayersGraveyard(_, owner) => {
            living.retain(|&p| p == owner);
            living
        }
        TargetSpec::Object(f)
        | TargetSpec::Spell(f)
        | TargetSpec::StackOrBattlefield(f)
        | TargetSpec::ObjectOrCardInAnyGraveyard(f)
        | TargetSpec::PermanentOrSuspended(f)
        | TargetSpec::AbilityOnStack(f)
        | TargetSpec::SpellOrAbility(f)
        | TargetSpec::OpponentOrObject(f)
        | TargetSpec::PlayerOrObject(f) => {
            match filter_player_scope(f) {
                FilterPlayerScope::All => {}
                FilterPlayerScope::OpponentsOnly => living.retain(|&p| state.is_opponent(p, you)),
                FilterPlayerScope::NotYou => living.retain(|&p| p != you),
                FilterPlayerScope::YouOnly => living.retain(|&p| p == you),
            }
            living
        }
        _ => living,
    }
}

/// Whether `options` satisfies [`baylee_cards_dsl::TargetConstraint::OnePerPlayer`]
/// for `spec` with minimum `min` (CR 115.1: optional `min == 0` skips players
/// with no legal targets; mandatory `min > 0` requires every seat in scope to
/// have at least one legal target).
#[must_use]
pub fn one_per_player_satisfied(
    state: &GameState,
    spec: &TargetSpec,
    you: PlayerId,
    options: &[ObjectId],
    min: u8,
) -> bool {
    if min == 0 {
        return true;
    }
    let seats = one_per_player_seats(state, spec, you);
    !seats.is_empty()
        && seats.iter().all(|&p| {
            options
                .iter()
                .any(|&id| same_controller_group(state, id) == Some(p))
        })
}

/// Candidate pool for one target group when checking joint completability under
/// [`baylee_cards_dsl::TargetConstraint::DistinctFromPriorTargetGroups`].
#[derive(Clone, Debug)]
pub(crate) struct DistinctGroupPool {
    pub needed: usize,
    pub distinct_from_prior: bool,
    pub objects: Vec<ObjectId>,
    pub players: Vec<PlayerId>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum DistinctItem {
    Object(ObjectId),
    Player(PlayerId),
}

fn choose_distinct_and_complete(
    candidates: &[DistinctItem],
    start: usize,
    to_pick: usize,
    prior_objects: &mut Vec<ObjectId>,
    prior_players: baylee_core::ids::SeatSet,
    tail: &[DistinctGroupPool],
) -> bool {
    if to_pick == 0 {
        return can_complete_target_groups(prior_objects, prior_players, tail);
    }
    if candidates.len().saturating_sub(start) < to_pick {
        return false;
    }
    let max_idx = candidates.len() - to_pick;
    for i in start..=max_idx {
        match candidates[i] {
            DistinctItem::Object(id) => {
                let added = !prior_objects.contains(&id);
                if added {
                    prior_objects.push(id);
                }
                let ok = choose_distinct_and_complete(
                    candidates,
                    i + 1,
                    to_pick - 1,
                    prior_objects,
                    prior_players,
                    tail,
                );
                if added {
                    prior_objects.pop();
                }
                if ok {
                    return true;
                }
            }
            DistinctItem::Player(p) => {
                let mut next_players = prior_players;
                next_players.insert(p);
                if choose_distinct_and_complete(
                    candidates,
                    i + 1,
                    to_pick - 1,
                    prior_objects,
                    next_players,
                    tail,
                ) {
                    return true;
                }
            }
        }
    }
    false
}

/// Whether `remaining` target groups have at least one valid joint assignment
/// given `prior_objects` and `prior_players` already chosen in earlier groups
/// (CR 601.2c, CR 602.2b, CR 603.3d).
pub(crate) fn can_complete_target_groups(
    prior_objects: &[ObjectId],
    prior_players: baylee_core::ids::SeatSet,
    remaining: &[DistinctGroupPool],
) -> bool {
    let Some(first_mandatory) = remaining.iter().position(|g| g.needed > 0) else {
        return true;
    };
    let active = &remaining[first_mandatory..];
    let head = &active[0];
    let tail = &active[1..];
    let avail_objs: Vec<ObjectId> = if head.distinct_from_prior {
        head.objects
            .iter()
            .copied()
            .filter(|id| !prior_objects.contains(id))
            .collect()
    } else {
        head.objects.clone()
    };
    let avail_players: Vec<PlayerId> = if head.distinct_from_prior {
        head.players
            .iter()
            .copied()
            .filter(|p| !prior_players.contains(*p))
            .collect()
    } else {
        head.players.clone()
    };
    if avail_objs.len() + avail_players.len() < head.needed {
        return false;
    }
    if !tail.iter().any(|g| g.needed > 0 && g.distinct_from_prior) {
        return can_complete_target_groups(prior_objects, prior_players, tail);
    }
    // Hall / pigeonhole bound: later groups consume at most `later_demand`
    // items, so testing `head.needed + later_demand` available items from
    // `head` (free items first) is both necessary and sufficient.
    let total_demand: usize = active.iter().map(|g| g.needed).sum();
    let mut bounded: Vec<DistinctItem> = Vec::with_capacity(total_demand);
    let in_later = |item: DistinctItem| {
        tail.iter()
            .filter(|g| g.needed > 0 && g.distinct_from_prior)
            .any(|g| match item {
                DistinctItem::Object(id) => g.objects.contains(&id),
                DistinctItem::Player(p) => g.players.contains(&p),
            })
    };
    for &id in &avail_objs {
        if bounded.len() < total_demand && !in_later(DistinctItem::Object(id)) {
            bounded.push(DistinctItem::Object(id));
        }
    }
    for &p in &avail_players {
        if bounded.len() < total_demand && !in_later(DistinctItem::Player(p)) {
            bounded.push(DistinctItem::Player(p));
        }
    }
    for &id in &avail_objs {
        if bounded.len() < total_demand && in_later(DistinctItem::Object(id)) {
            bounded.push(DistinctItem::Object(id));
        }
    }
    for &p in &avail_players {
        if bounded.len() < total_demand && in_later(DistinctItem::Player(p)) {
            bounded.push(DistinctItem::Player(p));
        }
    }
    let mut prior_vec = prior_objects.to_vec();
    choose_distinct_and_complete(
        &bounded,
        0,
        head.needed,
        &mut prior_vec,
        prior_players,
        tail,
    )
}

/// Applies [`baylee_cards_dsl::TargetConstraint::DistinctFromPriorTargetGroups`]
/// (both backward exclusion of `prior_objects` / `prior_players` and forward
/// completability across `later_groups` when choosing a single target).
pub(crate) fn retain_distinct_group_options(
    req: baylee_cards_dsl::TargetReq,
    options: &mut Vec<ObjectId>,
    player_options: &mut Vec<PlayerId>,
    prior_objects: &[ObjectId],
    prior_players: baylee_core::ids::SeatSet,
    later_groups: &[DistinctGroupPool],
) {
    if req.constraint() == Some(baylee_cards_dsl::TargetConstraint::DistinctFromPriorTargetGroups) {
        options.retain(|id| !prior_objects.contains(id));
        player_options.retain(|p| !prior_players.contains(*p));
    }
    if req.max == 1
        && !req.count_is_x
        && later_groups
            .iter()
            .any(|g| g.needed > 0 && g.distinct_from_prior)
    {
        options.retain(|&id| {
            let mut next_objs = prior_objects.to_vec();
            if !next_objs.contains(&id) {
                next_objs.push(id);
            }
            can_complete_target_groups(&next_objs, prior_players, later_groups)
        });
        player_options.retain(|&p| {
            let mut next_players = prior_players;
            next_players.insert(p);
            can_complete_target_groups(prior_objects, next_players, later_groups)
        });
    }
}
