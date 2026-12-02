//! `dis/ragamuffyn.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn ragamuffyn() -> CardIndex {
    card_index("20d09deb-6b78-4aa9-93c2-81385e0091a9")
}

/// Hellbent: `{T}`, sacrificing a creature or land draws a card, and is only
/// activatable when you have no cards in hand.
#[test]
fn ragamuffyn_requires_hellbent_and_sacrifices_creature_or_land_to_draw() {
    let mut e = lk::game(
        SEED,
        &[ragamuffyn(), grizzly_bears(), forest()],
        &[],
        &[plains()],
        &[],
    );
    let bear = lk::obj(&e, lk::P0, grizzly_bears());

    assert!(
        !lk::offered(&e, ragamuffyn(), lk::P0, 0),
        "cannot activate Ragamuffyn with a card in hand"
    );

    play_land(&mut e, lk::P0, plains());
    assert_eq!(hand_size(&e, lk::P0), 0);
    assert!(lk::offered(&e, ragamuffyn(), lk::P0, 0));

    activate(&mut e, lk::P0, ragamuffyn(), 0);
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![bear],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert_eq!(lk::zone_of(&e, bear), Zone::Graveyard);
    assert_eq!(hand_size(&e, lk::P0), 1);
}
