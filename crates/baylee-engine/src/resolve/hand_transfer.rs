//! A hand's owner orders its simultaneous movement onto their library.
#[allow(clippy::wildcard_imports)]
use super::*;

pub(super) fn all_to_top(
    state: &GameState,
    res: &mut Resolution,
    who: PlayerRel,
) -> Option<Pending> {
    let players: Vec<PlayerId> = players_of(who, state, res.controller, res)
        .into_iter()
        .collect();
    all_to_top_next(state, res, players)
}

pub(super) fn all_to_top_next(
    state: &GameState,
    res: &mut Resolution,
    mut players: Vec<PlayerId>,
) -> Option<Pending> {
    while !players.is_empty() {
        let player = players.remove(0);
        let cards = state.zones.list(ZoneLocation::Hand(player)).clone();
        if cards.is_empty() {
            continue;
        }
        let count = cards.len() as u32;
        res.awaiting = Some(AwaitingOp::HandToTop {
            player,
            remaining: players,
            count: None,
        });
        return Some(Pending::Arrange {
            player,
            cards,
            piles: vec![ArrangePile::all_of(ArrangePlace::LibraryTop, count)],
            prompt: ArrangePrompt::Order,
        });
    }
    None
}

pub(super) fn place(
    state: &mut GameState,
    res: &mut Resolution,
    player: PlayerId,
    remaining_players: Vec<PlayerId>,
    count: Option<u8>,
    top: &[ObjectId],
) -> Option<Pending> {
    let moves: Vec<_> = top
        .iter()
        .copied()
        .map(|card| (card, ZoneLocation::Library(player)))
        .collect();
    if let Some(pending) = ask_commander_replace(state, res, &moves) {
        let Some(AwaitingOp::CommanderReplace { asked, remaining }) = res.awaiting.take() else {
            unreachable!("commander replacement");
        };
        res.awaiting = Some(AwaitingOp::SelectedCommander {
            operation: Box::new(AwaitingOp::HandToTopPlace {
                player,
                remaining: remaining_players,
                count,
            }),
            chosen: top.to_vec(),
            asked,
            remaining,
        });
        return Some(pending);
    }
    for &card in top.iter().rev() {
        let _ = state.move_object(
            card,
            ZoneLocation::Library(player),
            ZonePosition::Top,
            Cause::Effect,
        );
    }
    if remaining_players.is_empty() {
        return None;
    }
    match count {
        Some(n) => private_library::hand_on_top_next(state, res, remaining_players, n),
        None => all_to_top_next(state, res, remaining_players),
    }
}
