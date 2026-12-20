//! `enchantments/mv_4/rowen.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn rowen() -> CardIndex {
    card_index("eb44f5eb-1c6a-49f0-9751-23d167bf8288")
}

/// Draws `P0`'s first card of `active`'s turn, `top`, off an Ancestral Recall;
/// returns how many cards came beside the three.
fn extra_cards(top: CardIndex, active: PlayerId) -> usize {
    let mut e = lk::game_now(SEED, &[rowen()], &[], &[index::ANCESTRAL_RECALL, top], &[]);
    let card = lk::put_on_top(&mut e, P0, top);
    pass_until(&mut e, |e| {
        e.state().turn.active == active
            && e.state().turn.phase == Phase::FirstMain
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == P0)
    });
    let before = e.state().zones.list(ZoneLocation::Hand(P0)).len();
    lk::float(&mut e, P0, &[(ManaColor::Blue, 1)]);
    cast_with_floating(&mut e, P0, index::ANCESTRAL_RECALL);
    lk::aim_player(&mut e, P0);
    lk::settle(&mut e);
    let shown: Vec<_> = e
        .state()
        .journal
        .entries()
        .iter()
        .filter_map(|entry| match &entry.event {
            baylee_engine::event::GameEvent::Revealed { cards, .. } => Some(cards.clone()),
            _ => None,
        })
        .flatten()
        .collect();
    assert_eq!(shown, [card], "the first card drawn, and only it");
    e.state().zones.list(ZoneLocation::Hand(P0)).len() - (before - 1 + 3)
}

/// "Reveal the first card you draw each turn. Whenever you reveal a basic land
/// card this way, draw a card.": on either player's turn, a basic land draws
/// and a nonbasic land or a creature card does not.
#[test]
fn rowen_draws_for_a_basic_land_drawn_first_on_any_turn() {
    for (top, draws) in [
        (index::ISLAND, 1),
        (index::STRIP_MINE, 0),
        (index::GRIZZLY_BEARS, 0),
    ] {
        assert_eq!(extra_cards(top, P0), draws, "{top:?} on your turn");
    }
    assert_eq!(extra_cards(index::ISLAND, P1), 1, "on the opponent's turn");
}

/// `COMPAT(rules_revision 5)`: below it the card was a stub that reveals and
/// draws nothing, as every conversion of an older record reads it.
#[test]
fn rowen_below_revision_5_does_nothing() {
    for revision in [0, 4] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[rowen()],
            &[],
            &[index::ANCESTRAL_RECALL, index::ISLAND],
            &[],
        );
        lk::put_on_top(&mut e, P0, index::ISLAND);
        let before = e.state().zones.list(ZoneLocation::Hand(P0)).len();
        lk::float(&mut e, P0, &[(ManaColor::Blue, 1)]);
        cast_with_floating(&mut e, P0, index::ANCESTRAL_RECALL);
        lk::aim_player(&mut e, P0);
        lk::settle(&mut e);
        assert_eq!(
            e.state().zones.list(ZoneLocation::Hand(P0)).len(),
            before - 1 + 3
        );
        assert!(!e.state().journal.entries().iter().any(|entry| matches!(
            entry.event,
            baylee_engine::event::GameEvent::Revealed { .. }
        )));
    }
}
