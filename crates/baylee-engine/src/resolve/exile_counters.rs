//! Counters placed on cards exiled after death, and counters removed from
//! a card chosen in exile. These are public-zone operations, not targets.

#[allow(clippy::wildcard_imports)] // family modules share the resolve vocabulary
use super::*;

/// Public exile piles in seat order, then each pile's stable object order.
/// No hidden zone or hash-map iteration contributes to this choice.
pub(super) fn candidates(
    state: &GameState,
    res: &Resolution,
    owner: PlayerRel,
    kind: baylee_cards_dsl::CounterKind,
    n: u16,
) -> Vec<ObjectId> {
    if n == 0 {
        return Vec::new();
    }
    let owners = players_of(owner, state, res.controller, res);
    let mut cards = Vec::new();
    for seat in 0..state.players.len() {
        let pile = ZoneLocation::Exile(PlayerId::new(seat as u8));
        cards.extend(
            state
                .zones
                .list(pile)
                .iter()
                .copied()
                .filter(|id| eligible(state, *id, &owners, kind, n)),
        );
    }
    cards
}

fn eligible(
    state: &GameState,
    card: ObjectId,
    owners: &[PlayerId],
    kind: baylee_cards_dsl::CounterKind,
    n: u16,
) -> bool {
    n > 0
        && state.object(card).is_some_and(|object| {
            object.zone == crate::zone::Zone::Exile
                && object.is_card()
                && owners.contains(&object.owner)
                && object.counters.get(kind) >= n
        })
}

/// Exiles the card the trigger's event put into a graveyard, if it is still
/// that card there (CR 400.7), and says which one reached exile: a
/// replacement may have sent it elsewhere.
fn exile_event(state: &mut GameState, res: &Resolution) -> Option<ObjectId> {
    let card = subjects::event_in_graveyard(state, res)?.object;
    let owner = state.object(card)?.owner;
    if let Some(object) = state.object_mut(card) {
        object.kind = ObjectKind::Card;
    }
    let _ = state.move_object(
        card,
        ZoneLocation::Exile(owner),
        ZonePosition::Top,
        Cause::Effect,
    );
    state
        .object(card)
        .is_some_and(|object| object.zone == crate::zone::Zone::Exile)
        .then_some(card)
}

pub(super) fn exec(state: &mut GameState, res: &mut Resolution, op: Effect) -> Option<Pending> {
    match op {
        Effect::ExileEventFromGraveyardWithCounters { kind, n } => {
            // Counters belong on the exiled incarnation only, never on a
            // card that went somewhere else.
            if let Some(card) = exile_event(state, res) {
                crate::replacement::put_counters_by(state, res.controller, card, kind, n);
            }
            None
        }
        Effect::ExileEventCardFromGraveyard => {
            exile_event(state, res);
            None
        }
        Effect::ExileTargetsWithCounters { target, kind, n } => {
            for target_id in zones::moving_objects(state, res, target) {
                let owner = state.object(target_id).map_or(res.controller, |o| o.owner);
                if let Some(object) = state.object_mut(target_id) {
                    object.kind = ObjectKind::Card;
                }
                let _ = state.move_object(
                    target_id,
                    ZoneLocation::Exile(owner),
                    ZonePosition::Top,
                    Cause::Effect,
                );
                if state
                    .object(target_id)
                    .is_some_and(|object| object.zone == crate::zone::Zone::Exile)
                {
                    crate::replacement::put_counters_by(state, res.controller, target_id, kind, n);
                }
            }
            None
        }
        Effect::RemoveCountersFromChosenExile { owner, kind, n } => {
            let options = candidates(state, res, owner, kind, n);
            if options.is_empty() {
                return None;
            }
            res.awaiting = Some(AwaitingOp::RemoveCountersFromChosenExile { owner, kind, n });
            Some(Pending::ChooseCards {
                player: res.controller,
                options,
                min: 1,
                max: 1,
                prompt: ChoicePrompt::Generic,
                total: None,
            })
        }
        Effect::CountersInExile { card, kind, amount } => {
            let n = u16::try_from(amount2(&amount, state, res.controller, res)).unwrap_or(u16::MAX);
            for id in cards_in_exile(state, res, card)
                .into_iter()
                .filter(|_| n > 0)
            {
                crate::replacement::put_counters_by(state, res.controller, id, kind, n);
            }
            None
        }
        Effect::GainSuspend { card } => {
            for id in cards_in_exile(state, res, card) {
                if let Some(object) = state.object_mut(id)
                    && !object.riders.contains(&crate::object::Rider::Suspend)
                {
                    object.riders.push(crate::object::Rider::Suspend);
                }
            }
            None
        }
        _ => unreachable!("only exile-counter operations are dispatched here"),
    }
}

/// The cards `card` names that are in exile; a token or a copy of a spell is
/// no card and does not stay there.
fn cards_in_exile(state: &GameState, res: &Resolution, card: TargetSpec) -> Vec<ObjectId> {
    zones::moving_objects(state, res, card)
        .into_iter()
        .filter(|id| {
            state
                .object(*id)
                .is_some_and(|object| object.zone == crate::zone::Zone::Exile && object.is_card())
        })
        .collect()
}

/// Refuse an answer whose public-zone card ceased to be a legal choice.
/// This runs before resuming, so the conditional effects bought by the
/// removal cannot run without their payment.
pub(crate) fn valid_answer(state: &GameState, res: &Resolution, chosen: &[ObjectId]) -> bool {
    let Some(AwaitingOp::RemoveCountersFromChosenExile { owner, kind, n }) = res.awaiting else {
        return true;
    };
    let [card] = chosen else {
        return false;
    };
    eligible(
        state,
        *card,
        &players_of(owner, state, res.controller, res),
        kind,
        n,
    )
}

pub(super) fn finish_removal(
    state: &mut GameState,
    res: &Resolution,
    owner: PlayerRel,
    kind: baylee_cards_dsl::CounterKind,
    n: u16,
    chosen: &[ObjectId],
) {
    let Some(&card) = chosen.first() else {
        return;
    };
    // Keep this check beside the mutation too: direct resolution callers do
    // not necessarily pass through the engine's public-answer validation.
    if eligible(
        state,
        card,
        &players_of(owner, state, res.controller, res),
        kind,
        n,
    ) {
        crate::replacement::remove_counters_by(state, card, kind, n, Some(res.controller));
    }
}
