//! Ordered graveyard targets, with command-zone choices before any card
//! moves, and the top card of a graveyard named without a target (CR 404.2).
#[allow(clippy::wildcard_imports)]
use super::*;

pub(super) fn begin(state: &mut GameState, res: &mut Resolution) -> Option<Pending> {
    let player = res.target_players.iter().next()?;
    let cards: Vec<_> = res
        .second_targets
        .iter()
        .copied()
        .filter(|&card| {
            state.object(card).is_some_and(|object| {
                object.zone == crate::zone::Zone::Graveyard && object.owner == player
            })
        })
        .collect();
    if cards.len() <= 1 {
        return place(state, res, player, cards);
    }
    let count = u32::try_from(cards.len()).unwrap_or(u32::MAX);
    res.awaiting = Some(AwaitingOp::GraveyardToTopOrder { player });
    Some(Pending::Arrange {
        player: res.controller,
        cards,
        piles: vec![ArrangePile::all_of(ArrangePlace::LibraryTop, count)],
        prompt: ArrangePrompt::Order,
    })
}

pub(super) fn place(
    state: &mut GameState,
    res: &mut Resolution,
    player: PlayerId,
    cards: Vec<ObjectId>,
) -> Option<Pending> {
    let moves: Vec<_> = cards
        .iter()
        .map(|&card| (card, ZoneLocation::Library(player)))
        .collect();
    if let Some(question) = ask_commander_replace(state, res, &moves) {
        let Some(AwaitingOp::CommanderReplace { asked, remaining }) = res.awaiting.take() else {
            unreachable!("commander replacement continuation")
        };
        res.awaiting = Some(AwaitingOp::SelectedCommander {
            operation: Box::new(AwaitingOp::GraveyardToTopOrdered {
                player,
                cards: cards.clone(),
            }),
            chosen: cards,
            asked,
            remaining,
        });
        return Some(question);
    }
    for card in cards.into_iter().rev() {
        let _ = state.move_object(
            card,
            ZoneLocation::Library(player),
            ZonePosition::Top,
            Cause::Effect,
        );
    }
    None
}

/// `Effect::PutOnTopInAnyOrder`: those of the cards that are the player's own
/// go on top of their library, in the order they say (CR 401.4).
pub(super) fn any_order(
    state: &mut GameState,
    res: &mut Resolution,
    cards: baylee_cards_dsl::DefinedObjects,
) -> Option<Pending> {
    let player = res.controller;
    let cards: Vec<ObjectId> = super::wave15b::resolve_defined_objects(state, res, cards)
        .into_iter()
        .map(|card| card.object)
        .filter(|&card| {
            state
                .object(card)
                .is_some_and(|object| object.owner == player)
        })
        .collect();
    if cards.len() <= 1 {
        return place(state, res, player, cards);
    }
    let count = u32::try_from(cards.len()).unwrap_or(u32::MAX);
    res.awaiting = Some(AwaitingOp::GraveyardToTopOrder { player });
    Some(Pending::Arrange {
        player,
        cards,
        piles: vec![ArrangePile::all_of(ArrangePlace::LibraryTop, count)],
        prompt: ArrangePrompt::Order,
    })
}

/// The top card of `owner`'s graveyard that `filter` matches; with
/// `only_the_top`, only if it is the graveyard's very top card.
pub(super) fn find(
    state: &GameState,
    res: &Resolution,
    owner: PlayerId,
    filter: &Filter,
    only_the_top: bool,
) -> Option<ObjectId> {
    let cards = state.zones.list(ZoneLocation::Graveyard(owner));
    let asked = if only_the_top { 1 } else { cards.len() };
    cards
        .iter()
        .rev()
        .take(asked)
        .filter_map(|id| state.object(*id))
        .find(|card| {
            eval::matches_with_context(filter, state, card, res.controller, res.rule_context())
        })
        .map(|card| card.id)
}

/// Names that card for the rest of the resolution, as a chosen target would
/// be, though nothing was targeted (CR 115.1).
pub(super) fn name_it(
    state: &GameState,
    res: &mut Resolution,
    owner: PlayerId,
    filter: &Filter,
    only_the_top: bool,
) {
    let Some(card) =
        find(state, res, owner, filter, only_the_top).and_then(|card| state.object(card))
    else {
        return;
    };
    let lki = TargetLki {
        id: card.id,
        version: card.version,
        controller: card.controller,
        chars: card.characteristics().clone(),
    };
    res.targets.push(lki.id);
    res.target_lki.get_or_insert_default().push(lki);
}
