//! CR 101.4, 101.4a. Each player identifies cards in their own hand.
//! Only after the last choice does anyone see the cards in exile.
#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_cards_dsl::ChooseMove;
use baylee_core::ids::DamageSourceRef;

pub(super) fn ask(
    state: &mut GameState,
    res: &mut Resolution,
    count: u8,
    mut remaining: Vec<PlayerId>,
    selected: Vec<(PlayerId, DamageSourceRef)>,
) -> Option<Pending> {
    while let Some(player) = remaining.pop() {
        let options = state.zones.list(ZoneLocation::Hand(player));
        if options.is_empty() || state.has_left(player) {
            continue;
        }
        let take = count.min(u8::try_from(options.len()).unwrap_or(u8::MAX));
        res.awaiting = Some(AwaitingOp::ExileHands {
            player,
            count,
            remaining,
            selected,
        });
        return Some(Pending::ChooseCards {
            player,
            options: options.clone(),
            min: take,
            max: take,
            prompt: ChoicePrompt::Generic,
            total: None,
        });
    }
    for (player, card) in selected {
        if !state.has_left(player)
            && state
                .zones
                .list(ZoneLocation::Hand(player))
                .contains(&card.object)
            && state
                .object(card.object)
                .is_some_and(|o| o.version == card.version)
        {
            wave13a::apply_single_choose_move(
                state,
                res,
                res.controller,
                card.object,
                ChooseMove::Exile,
            );
        }
    }
    None
}
