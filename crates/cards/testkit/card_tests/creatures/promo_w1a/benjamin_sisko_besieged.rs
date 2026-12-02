//! `cards/creatures/promo_w1a/benjamin_sisko_besieged.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn benjamin_sisko_besieged() -> CardIndex {
    card_index("f1416577-97d0-4d6c-afd2-455798556d4c")
}

/// Benjamin Sisko, Besieged ({4}{G}{G} 5/5 Legendary Human Officer):
/// "Play with the top card of your library revealed.
/// You may play lands and cast creature spells from the top of your library."
#[test]
fn benjamin_sisko_besieged_reveals_top_and_allows_lands_and_creatures_only() {
    let mut e = lk::game(
        SEED,
        &[benjamin_sisko_besieged()],
        &[],
        &[grizzly_bears(), lightning_bolt()],
        &[],
    );
    assert!(e.state().library_top_revealed(lk::P0));
    assert!(!e.state().library_top_revealed(lk::P1));

    // Top card of P0's library is a filler Forest: legal to play as a land.
    let top_land = *e
        .state()
        .zones
        .list(ZoneLocation::Library(lk::P0))
        .last()
        .expect("library has a top land");
    let Pending::Priority { legal, .. } = e.pending().clone() else {
        panic!("expected priority, got {:?}", e.pending());
    };
    assert!(legal.lands.contains(&top_land));
    e.apply(lk::P0, PlayerAction::PlayLand { card: top_land })
        .expect("playing a land from the top of library succeeds");
    assert_eq!(lk::zone_of(&e, top_land), Zone::Battlefield);

    // Put a creature card on top of P0's library: castable from top.
    let bears = in_hand(&e, lk::P0, grizzly_bears()).expect("Bears in hand");
    e.dev_state_mut(lk::P0)
        .unwrap()
        .move_object(
            bears,
            ZoneLocation::Library(lk::P0),
            ZonePosition::Top,
            Cause::Effect,
        )
        .unwrap();
    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 2)]);
    let Pending::Priority { legal, .. } = e.pending().clone() else {
        panic!("expected priority, got {:?}", e.pending());
    };
    assert!(legal.castable.contains(&bears));
    e.apply(lk::P0, PlayerAction::CastSpell { card: bears })
        .expect("casting a creature spell from top of library succeeds");
    lk::settle(&mut e);
    assert!(on_battlefield(&e, lk::P0, grizzly_bears()).is_some());

    // Put a noncreature instant on top of P0's library: NOT castable from top.
    let bolt = in_hand(&e, lk::P0, lightning_bolt()).expect("Bolt in hand");
    e.dev_state_mut(lk::P0)
        .unwrap()
        .move_object(
            bolt,
            ZoneLocation::Library(lk::P0),
            ZonePosition::Top,
            Cause::Effect,
        )
        .unwrap();
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    let Pending::Priority { legal, .. } = e.pending().clone() else {
        panic!("expected priority, got {:?}", e.pending());
    };
    assert!(
        !legal.castable.contains(&bolt),
        "noncreature spells may not be cast from the top of the library"
    );
}
