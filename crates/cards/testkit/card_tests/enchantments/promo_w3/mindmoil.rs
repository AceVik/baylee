//! `cards/2005/src/rav/mindmoil.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn mindmoil() -> CardIndex {
    card_index("41e4ba67-d038-4d0a-b740-709cb2350192")
}

/// `Mindmoil` ({4}{R}, Enchantment):
/// Whenever you cast a spell, puts the cards in your hand onto the bottom of
/// your library in chosen order and draws that many cards (opponent spells ignored).
#[test]
fn mindmoil_tucks_hand_and_draws_that_many_when_you_cast_a_spell() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .battlefield(0, &[mindmoil(), mountain(), mountain()])
        .battlefield(1, &[forest(), forest()])
        .hand(0, &[shock(), forest(), plains(), swamp()])
        .hand(1, &[grizzly_bears()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // Top 3 library cards are Islands; remaining 3 cards in hand are Forest, Plains, Swamp.
    let shock_card = in_hand(&engine, p0, shock()).unwrap();
    let other_hand: Vec<ObjectId> = engine
        .state()
        .zones
        .list(ZoneLocation::Hand(p0))
        .iter()
        .copied()
        .filter(|&id| id != shock_card)
        .collect();
    assert_eq!(other_hand.len(), 3);

    cast_from_hand(&mut engine, p0, shock());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::Arrange { .. })
    });
    let Pending::Arrange { player, cards, .. } = engine.pending().clone() else {
        unreachable!()
    };
    assert_eq!(player, p0);
    assert_eq!(cards.len(), 3);
    engine
        .apply(p0, PlayerAction::Arrange { piles: vec![cards] })
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    // Original 3 lands went to library bottom, replaced by 3 drawn Islands, plus Shock dealt 2.
    assert_eq!(life_of(&engine, p1), 18);
    let new_hand = engine.state().zones.list(ZoneLocation::Hand(p0));
    assert_eq!(new_hand.len(), 3);
    assert!(new_hand.iter().all(|id| !other_hand.contains(id)));

    // Opponent casting Grizzly Bears does NOT trigger Mindmoil.
    reach_their_main_phase(&mut engine, p1);
    let p0_hand_before = engine.state().zones.list(ZoneLocation::Hand(p0)).clone();
    cast_from_hand(&mut engine, p1, grizzly_bears());
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)),
        &p0_hand_before
    );
}
