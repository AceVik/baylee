//! A reveal belongs to the successful draw, never an attempted or replaced
//! draw (CR 121.2, 121.6). Each source sees its own reveal.
use crate::{event::GameEvent, state::GameState};
use baylee_cards_dsl::Modifier;
use baylee_core::ids::{ObjectId, PlayerId};

pub(super) fn reveal(state: &mut GameState, player: PlayerId, card: ObjectId) {
    if !state.effects.may_reveal_or_change_hand_size() {
        return;
    }
    for fx in state.effects.iter() {
        if let (Modifier::RevealsEveryDraw, Some(source)) = (fx.modifier, fx.source) {
            state.journal.record(GameEvent::Revealed {
                player,
                cards: vec![card],
            });
            state.journal.record(GameEvent::DrawRevealed {
                source,
                player,
                object: card,
            });
        }
    }
}
