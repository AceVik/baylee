//! `cards/sorceries/mv_1/prophecy.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::preset::RULES_REVISION;

fn prophecy() -> CardIndex {
    card_index("8dcf15fd-f000-4424-b74c-22fc2642b8c3")
}

/// Prophecy resolves at player 1 with `top` on top of their library. Returns
/// the game and that card.
fn cast(revision: u16, top: CardIndex) -> (Engine<RegistryLookup>, ObjectId) {
    let mut e = lk::game_at(revision, SEED, &[], &[], &[prophecy()], &[top]);
    let card = lk::put_on_top(&mut e, lk::P1, top);
    lk::float(&mut e, lk::P0, &[(ManaColor::White, 1)]);
    cast_with_floating(&mut e, lk::P0, prophecy());
    assert!(
        e.apply(lk::P0, PlayerAction::ChoosePlayer(lk::P0)).is_err(),
        "target opponent"
    );
    lk::aim_player(&mut e, lk::P1);
    lk::settle(&mut e);
    (e, card)
}

/// "Reveal the top card of target opponent's library. If it's a land, you gain
/// 1 life. Then that player shuffles. Draw a card at the beginning of the next
/// turn's upkeep." A land gains the life, another card does not; the card
/// stays in the library and is shuffled away from the top either way. Below
/// revision 6 no life was gained.
#[test]
fn prophecy_gains_a_life_for_a_land_on_top() {
    for (revision, top, life) in [
        (RULES_REVISION, mountain(), 21),
        (RULES_REVISION, gray_ogre(), 20),
        (5, mountain(), 20),
    ] {
        let (mut e, card) = cast(revision, top);
        assert_eq!((lk::life(&e, lk::P0), lk::life(&e, lk::P1)), (life, 20));
        let library = e.state().zones.list(ZoneLocation::Library(lk::P1)).clone();
        assert!(library.contains(&card), "it is not taken out");
        assert_ne!(library.last(), Some(&card), "that player shuffles");
        let hand = lk::cards_in_hand(&e, lk::P0);
        reach_their_main_phase(&mut e, lk::P1);
        assert_eq!(lk::cards_in_hand(&e, lk::P0), hand + 1);
    }
}
