//! Effects of the lane "mixed2".

use super::{Resolution, players_of};
use crate::object::ObjectKind;
use crate::state::GameState;
use crate::zone::ZoneLocation;
use baylee_cards_dsl::{Duration, Modifier, PlayerRel, SearchDest, TargetSpec};
use baylee_core::ids::{ObjectId, PlayerId};

/// "Exile all but the bottom card of target player's library": the cards are
/// fixed for every library before the first of them moves, and a library with
/// no more than `keep` cards loses none.
pub(super) fn exile_all_but_bottom(
    state: &mut GameState,
    res: &Resolution,
    who: PlayerRel,
    keep: u32,
    face_down: bool,
) {
    let keep = usize::try_from(keep).unwrap_or(usize::MAX);
    let cards: Vec<(PlayerId, ObjectId)> = players_of(who, state, res.controller, res)
        .into_iter()
        .flat_map(|player| {
            let library = state.zones.list(ZoneLocation::Library(player));
            // The top of a library is the end of its list.
            library
                .iter()
                .skip(keep)
                .rev()
                .map(move |&card| (player, card))
                .collect::<Vec<_>>()
        })
        .collect();
    for (player, card) in cards {
        if face_down {
            super::hidden_exile::exile_unseen(state, res, card);
        } else {
            super::search::put_found(state, player, card, SearchDest::Exile);
        }
    }
}

/// What `target` names gains `ability`, about the one card that is remembered.
///
/// The effect that grants it has that card for its source, so the ability
/// knows it as the object it was granted by, and several abilities of one
/// creature each know their own. The link on the card ends when the card
/// leaves exile (CR 400.7); its acquisition is a number no ability printed on
/// the creature or copied to it has, so none of those finds the card.
pub(super) fn grant_about_remembered(
    state: &mut GameState,
    res: &Resolution,
    target: TargetSpec,
    ability: &'static baylee_cards_dsl::AbilityDef,
) {
    let Some(card) = res
        .subject
        .remembered()
        .and_then(<[_]>::first)
        .map(|card| card.reference)
        .filter(|card| super::subjects::is_current(state, *card))
    else {
        return;
    };
    let modifier = Modifier::GrantTriggeredDefinition(ability);
    let gaining = match target {
        TargetSpec::EventObject => super::subjects::event(state, res).into_iter().collect(),
        _ => super::zones::spec_objects(state, res, target)
            .into_iter()
            .filter_map(|id| state.source_identity(id))
            .collect::<Vec<_>>(),
    };
    for creature in gaining {
        if !super::subjects::is_current(state, creature)
            || state
                .object(creature.object)
                .is_none_or(|o| o.zone != crate::zone::Zone::Battlefield)
        {
            continue;
        }
        let filter = crate::effects::EffectFilter::ObjectIs(creature.object, creature.version);
        if !crate::permanent_guards::permits_resolution_effect(
            state,
            filter,
            modifier,
            res.controller,
        ) {
            continue;
        }
        let timestamp = state.next_timestamp();
        if let Some(exiled) = state.object_mut(card.object) {
            exiled.riders.push(crate::object::Rider::LinkedExile {
                source: creature,
                acquisition: timestamp,
            });
        }
        state.effects.register(crate::effects::ContinuousEffect {
            id: baylee_core::ids::EffectId::new(0),
            source: Some(card.object),
            controller: res.controller,
            origin: crate::effects::EffectOrigin::Resolution,
            layer: modifier.layer(),
            timestamp,
            duration: Duration::Indefinitely,
            filter,
            modifier,
        });
    }
}

/// "You may cast this card for as long as it remains exiled."
pub(super) fn may_cast_while_exiled(
    state: &mut GameState,
    res: &Resolution,
    card: Option<baylee_core::ids::DamageSourceRef>,
) {
    let Some(card) = card.filter(|card| {
        super::subjects::is_current(state, *card)
            && state
                .object(card.object)
                .is_some_and(|o| o.zone == crate::zone::Zone::Exile)
    }) else {
        return;
    };
    super::permissions::grant_exile_permission(
        state,
        res,
        card.object,
        baylee_cards_dsl::ExilePermission::cast(baylee_cards_dsl::PlayWindow::WhileExiled),
    );
}

/// The exiled card the resolving ability was granted about.
pub(super) fn card_of_grant(
    state: &GameState,
    res: &Resolution,
) -> Option<baylee_core::ids::DamageSourceRef> {
    let card = super::granted_source(state, res.on_stack)?;
    let creature = super::subjects::source(state, res)?;
    let object = state.object(card.object)?;
    (object.version == card.version
        && object.zone == crate::zone::Zone::Exile
        && object.riders.iter().any(|rider| {
            matches!(rider, crate::object::Rider::LinkedExile { source, .. } if *source == creature)
        }))
    .then_some(card)
}

/// "… don't untap during their next untap step".
pub(super) fn dont_untap_next(
    state: &mut GameState,
    res: &Resolution,
    who: PlayerRel,
    filter: &'static baylee_cards_dsl::Filter,
) {
    for player in players_of(who, state, res.controller, res) {
        let timestamp = state.next_timestamp();
        state.effects.register(crate::effects::ContinuousEffect {
            id: baylee_core::ids::EffectId::new(0),
            source: Some(res.source),
            controller: player,
            origin: crate::effects::EffectOrigin::Resolution,
            layer: Modifier::DoesNotUntap.layer(),
            timestamp,
            duration: Duration::UntilYourNextUntapStep,
            filter: crate::effects::EffectFilter::Dsl(filter),
            modifier: Modifier::DoesNotUntap,
        });
    }
}

/// "[Player] gets an emblem with …": owned and controlled by whoever gets it
/// (CR 114.2).
pub(super) fn create_emblem(
    state: &mut GameState,
    res: &Resolution,
    player: PlayerId,
    abilities: &'static [baylee_cards_dsl::AbilityDef],
) {
    let name = match state.object(res.source) {
        Some(o) => o.base.name,
        None => state.names.intern("emblem"),
    };
    let id = state.create_bare(
        player,
        ObjectKind::Emblem,
        name,
        ZoneLocation::Command(player),
    );
    if let Some(obj) = state.object_mut(id) {
        // No card prints an emblem's list.
        obj.take_abilities(crate::object::AbilityList {
            acquisition: 0,
            token: None,
            abilities: abilities.into(),
            printed: None,
        });
    }
}

/// "Activate only if …" on a loyalty ability (CR 602.5b): whether what its first
/// effect asks for holds.
pub(crate) fn activation_allowed(
    state: &GameState,
    you: PlayerId,
    source: ObjectId,
    effects: &[baylee_cards_dsl::Effect],
) -> bool {
    match effects.first() {
        Some(baylee_cards_dsl::Effect::ActivateOnlyIf { condition }) => {
            crate::eval::condition_holds(state, you, source, *condition)
        }
        _ => true,
    }
}
