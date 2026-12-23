//! Instructions to another player, and to a permanent the instruction names
//! itself.

#[allow(clippy::wildcard_imports)] // the interpreter vocabulary
use super::*;
use crate::effects::{ContinuousEffect, EffectFilter, EffectOrigin};
use crate::zone::Zone;
use baylee_cards_dsl::{Duration, Filter, Modifier, TargetSpec};
use baylee_core::ids::{DamageSourceRef, EffectId};

/// Who the resolution belongs to while another player carries out the
/// instructions of an [`Effect::AsPlayer`].
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(in crate::resolve) struct ActingFrame {
    /// Effects left after the scope: the place its end is recognised by.
    pub(super) tail_from_end: usize,
    /// The controller the end of the scope gives back.
    pub(super) controller: PlayerId,
}

/// [`Effect::AsPlayer`]: opens the scope, and closes it when the same
/// instruction comes round again behind its body.
pub(super) fn as_player(
    state: &mut GameState,
    res: &mut Resolution,
    who: PlayerRel,
    effects: &'static [Effect],
    op: Effect,
) {
    let after_len = res.instructions_left();
    if let Some(frame) = res
        .subject
        .acting_frames
        .pop_if(|frame| frame.tail_from_end == after_len)
    {
        res.controller = frame.controller;
        state.active_exiler = Some(frame.controller);
        return;
    }
    let Some(player) = players_of(who, state, res.controller, res)
        .first()
        .copied()
        .filter(|&player| !state.has_left(player))
    else {
        return;
    };
    if effects.is_empty() {
        return;
    }
    res.subject.acting_frames.push(ActingFrame {
        tail_from_end: after_len,
        controller: std::mem::replace(&mut res.controller, player),
    });
    state.active_exiler = Some(player);
    let mut body = flatten(effects);
    body.push(op);
    let next = res.pc + 1;
    res.effects.splice(next..next, body);
}

/// The permanent an instruction names without targeting it: the event's, the
/// one the source is attached to, or the source. As it last existed, so a
/// caller that acts on the battlefield asks for that itself.
pub(super) fn named_permanent(
    state: &GameState,
    res: &Resolution,
    target: TargetSpec,
) -> Option<DamageSourceRef> {
    match target {
        TargetSpec::EventObject => subjects::event(state, res),
        TargetSpec::ThisObject => subjects::source(state, res),
        TargetSpec::Object(Filter::AttachedToBySource) => {
            attached_host(state, res).map(|(object, version)| DamageSourceRef { object, version })
        }
        _ => subjects::target(state, res, *res.targets.first()?),
    }
}

/// CR 723.3b, and the copy in exile goes with the designation (CR 723.3c).
pub(super) fn unprepare(state: &mut GameState, res: &Resolution, target: TargetSpec) {
    if let Some(permanent) = named_permanent(state, res, target)
        && subjects::on_battlefield(state, permanent)
    {
        state.unprepare(permanent);
        state.sync_prepared_copies();
    }
}

/// `Effect::GainControlOfSpell`: a spell that is still on the stack.
pub(super) fn gain_control_of_spell(state: &mut GameState, res: &Resolution, target: TargetSpec) {
    let Some(spell) = super::zones::spec_object(state, res, target) else {
        return;
    };
    if state
        .object(spell)
        .is_some_and(|o| o.zone == Zone::Stack && o.kind == ObjectKind::Spell)
        && let Some(object) = state.object_mut(spell)
    {
        object.set_controller(res.controller);
        state.board_state_changed();
    }
}

/// CR 701.12g with CR 701.12a: the creature is there and has the value, and
/// the player may gain or lose the difference, or nothing happens.
pub(super) fn exchange_life_with_source(
    state: &mut GameState,
    res: &Resolution,
    player: PlayerRel,
    toughness: bool,
) {
    let you = res.controller;
    let Some(source) = subjects::source(state, res).filter(|s| subjects::on_battlefield(state, *s))
    else {
        return;
    };
    let Some(player) = players_of(player, state, you, res).first().copied() else {
        return;
    };
    let value = state.object(source.object).and_then(|o| {
        let now = o.characteristics();
        if toughness { now.toughness } else { now.power }
    });
    let Some(value) = value else {
        return;
    };
    let life = state.players[usize::from(player.get())].life;
    let moved = i32::from(value) - life;
    let filter = EffectFilter::ObjectIs(source.object, source.version);
    let set = i16::try_from(life).unwrap_or(if life < 0 { i16::MIN } else { i16::MAX });
    let modifier = if toughness {
        Modifier::SetToughness(set)
    } else {
        Modifier::SetPower(set)
    };
    if moved != 0
        && (state.life_total_cant_change(player)
            || (moved < 0 && state.cant_lose_life(player))
            || (moved > 0 && state.cant_gain_life(player)))
        || !crate::permanent_guards::permits_resolution_effect(state, filter, modifier, you)
    {
        return;
    }
    if moved != 0 {
        state.change_life(player, moved, Cause::Effect);
    }
    let timestamp = state.next_timestamp();
    state.effects.register(ContinuousEffect {
        id: EffectId::new(0),
        source: Some(res.source),
        controller: you,
        origin: EffectOrigin::Resolution,
        layer: modifier.layer(),
        timestamp,
        duration: Duration::Indefinitely,
        filter,
        modifier,
    });
}

/// CR 725.2g: outside a combat phase nothing happens.
pub(super) fn end_combat_phase(state: &mut GameState) {
    if state.turn.phase == crate::turn::Phase::Combat {
        state.ending = Some(crate::state::Ending::CombatPhase);
    }
}

/// Everything `filter` matches goes to its owner at once.
pub(super) fn to_owners(state: &mut GameState, res: &Resolution, filter: &'static Filter) {
    let context = res.rule_context();
    let changes: Vec<(ObjectId, PlayerId)> = state
        .battlefield_seen()
        .filter_map(|id| state.object(id).map(|object| (id, object)))
        .filter(|(_, object)| {
            eval::matches_with_context(filter, state, object, res.controller, context)
        })
        .map(|(id, object)| (id, object.owner))
        .collect();
    gain_control(state, &changes);
}

/// Asks which of these card types is chosen; the answer is
/// [`resume_with_card_type`]'s.
pub(super) fn choose_card_type(
    res: &mut Resolution,
    types: &'static [baylee_core::types::TypeSet],
    choices: &'static [Effect],
) -> Option<Pending> {
    if types.is_empty() || types.len() != choices.len() {
        return None;
    }
    res.awaiting = Some(AwaitingOp::ChooseCardType { types, choices });
    Some(Pending::ChooseCardType {
        player: res.controller,
        options: types.to_vec(),
    })
}

/// Goes on with what stands beside the chosen card type.
///
/// # Panics
/// Panics if the resolution does not wait for a card type.
pub fn resume_with_card_type(
    state: &mut GameState,
    res: &mut Resolution,
    chosen: baylee_core::types::TypeSet,
) -> super::Flow {
    super::subjects::begin_resume(state, res);
    let Some(AwaitingOp::ChooseCardType { types, choices }) = res.awaiting.take() else {
        panic!("card-type choice suspended");
    };
    let selected: &'static [Effect] = types
        .iter()
        .position(|offered| *offered == chosen)
        .and_then(|at| choices.get(at))
        .map_or(&[], std::slice::from_ref);
    let flow = super::answers::run_fallback(state, res, selected);
    super::subjects::flush(state, res);
    flow
}

/// CR 732.1: what it already is, it does not become.
pub(super) fn become_day_or_night(state: &mut GameState, what: baylee_cards_dsl::DayOrNight) {
    use baylee_cards_dsl::DayOrNight;
    let day = match what {
        DayOrNight::Day => true,
        DayOrNight::Night => false,
        DayOrNight::TheOther => state.day_night == Some(crate::turn::DayNight::Night),
    };
    if day {
        state.become_day();
    } else {
        state.become_night();
    }
}

/// [`Effect::Conjure`]: each card is made and put where it goes, one after
/// the other; a library is shuffled once they are all in it.
pub(super) fn conjure(
    state: &mut GameState,
    res: &Resolution,
    what: &'static baylee_cards_dsl::Conjure,
) {
    use baylee_cards_dsl::ConjureTo;
    let you = res.controller;
    if state.has_left(you) || what.cards.is_empty() {
        return;
    }
    let (to, hosts) = match what.to {
        ConjureTo::Hand => (ZoneLocation::Hand(you), None),
        ConjureTo::Library => (ZoneLocation::Library(you), None),
        ConjureTo::Battlefield => (ZoneLocation::Battlefield, None),
        ConjureTo::AttachedToEach(filter) => {
            let hosts: Vec<DamageSourceRef> = state
                .battlefield_seen()
                .filter(|&id| {
                    state.object(id).is_some_and(|host| {
                        crate::eval::matches_with_context(
                            filter,
                            state,
                            host,
                            you,
                            res.rule_context(),
                        )
                    })
                })
                .filter_map(|id| state.source_identity(id))
                .collect();
            (ZoneLocation::Battlefield, Some(hosts))
        }
    };
    let count = hosts
        .as_ref()
        .map_or_else(|| amount2(&what.count, state, you, res) as usize, Vec::len);
    let mut made = Vec::new();
    for nth in 0..count {
        let card = match what.cards {
            [only] => *only,
            several => {
                let nth = state.rng.below(several.len() as u64);
                several[usize::try_from(nth).unwrap_or(0)]
            }
        };
        let host = hosts.as_ref().map(|hosts| hosts[nth]);
        made.extend(state.conjure(you, card, to, host));
    }
    if what.reveal && !made.is_empty() {
        state.journal.record(GameEvent::Revealed {
            player: you,
            cards: made,
        });
    }
    if what.to == ConjureTo::Library {
        state.shuffle_library(you);
    }
}

/// The objects [`Effect::WithRememberedObjects`] is about: everything the
/// delayed trigger was made for that is still the same object (CR 603.7c).
/// How each looks now is noted beside the targets of the resolution, where
/// an instruction about a target looks for it.
pub(super) fn remembered_together(
    state: &GameState,
    res: &mut Resolution,
) -> smallvec::SmallVec<[ObjectId; 2]> {
    let mut about = smallvec::SmallVec::new();
    let Some(on_stack) = state.object(res.on_stack) else {
        return about;
    };
    for rider in &on_stack.riders {
        let crate::object::Rider::DelayedReturnObject(remembered) = rider else {
            continue;
        };
        let Some(object) = state
            .object(remembered.object)
            .filter(|object| object.version == remembered.version)
        else {
            continue;
        };
        about.push(remembered.object);
        res.target_lki
            .get_or_insert_with(Default::default)
            .push(super::TargetLki {
                id: remembered.object,
                version: object.version,
                controller: object.controller,
                chars: object.characteristics().clone(),
            });
    }
    about
}

/// Whether the newest effect that says who controls `object` is already one
/// without an end that says `player`. A second one would have a later
/// timestamp and nothing between the two to be later than (CR 613.7), so it
/// would change nothing now, nor after any other effect ends.
pub(super) fn keeps_control(
    state: &GameState,
    object: &crate::object::GameObject,
    player: PlayerId,
) -> bool {
    state
        .effects
        .iter()
        .filter(|fx| {
            fx.layer == baylee_cards_dsl::Layer::Control
                && crate::effects::applies_to(state, fx, object)
        })
        .max_by_key(|fx| fx.timestamp)
        .is_some_and(|fx| {
            fx.controller == player
                && fx.source.is_none()
                && fx.duration == baylee_cards_dsl::Duration::Indefinitely
                && fx.modifier == baylee_cards_dsl::Modifier::GainControl
        })
}

/// [`Effect::DontUntapNextUntap`]: a rule about what each of the players
/// controls in the untap step, for as long as that step has not been.
pub(super) fn dont_untap_next_untap(
    state: &mut GameState,
    res: &Resolution,
    who: PlayerRel,
    filter: &'static Filter,
) {
    let modifier = baylee_cards_dsl::Modifier::DoesNotUntap;
    for player in super::players_of(who, state, res.controller, res) {
        let timestamp = state.next_timestamp();
        state.effects.register(crate::effects::ContinuousEffect {
            id: baylee_core::ids::EffectId::new(0),
            source: Some(res.source),
            controller: player,
            origin: crate::effects::EffectOrigin::Resolution,
            layer: modifier.layer(),
            timestamp,
            duration: baylee_cards_dsl::Duration::UntilYourNextUntapStep,
            filter: crate::effects::EffectFilter::Dsl(filter),
            modifier,
        });
    }
}
