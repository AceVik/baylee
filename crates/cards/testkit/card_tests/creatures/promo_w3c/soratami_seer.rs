//! Soratami Seer — {4}{U} — Creature — Moonfolk Wizard (2/3)
//! "Flying; {4}, Return two lands you control to their owners' hands: Discard your hand,
//!  then draw that many cards."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn soratami_seer() -> CardIndex {
    card_index("7b4ff283-ab2d-4eb2-8bd3-7398e4da0e95")
}

#[test]
fn soratami_seer_bounces_two_lands_discards_hand_and_draws_that_many_cards() {
    let mut e = lk::game(
        48,
        &[soratami_seer(), island(), plains()],
        &[],
        &[grizzly_bears(), lightning_bolt()],
        &[],
    );
    let seer = lk::obj(&e, lk::P0, soratami_seer());
    let lands = [lk::obj(&e, lk::P0, island()), lk::obj(&e, lk::P0, plains())];
    let lib_before = e.state().zones.list(ZoneLocation::Library(lk::P0)).len();
    assert!(keywords(&e, seer).contains(KeywordSet::FLYING));

    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 4)]);
    activate(&mut e, lk::P0, soratami_seer(), 0);
    for land in lands {
        let Pending::ChooseCards { player, .. } = e.pending().clone() else {
            panic!("expected land return choice, got {:?}", e.pending());
        };
        assert_eq!(player, lk::P0);
        e.apply(
            lk::P0,
            PlayerAction::ChooseObjects {
                objects: vec![land],
            },
        )
        .unwrap();
    }
    lk::settle(&mut e);

    assert!(in_graveyard(&e, lk::P0, grizzly_bears()).is_some());
    assert!(in_graveyard(&e, lk::P0, lightning_bolt()).is_some());
    assert!(in_graveyard(&e, lk::P0, island()).is_some());
    assert!(in_graveyard(&e, lk::P0, plains()).is_some());
    assert_eq!(
        e.state().zones.list(ZoneLocation::Library(lk::P0)).len(),
        lib_before - 4
    );
    assert_eq!(e.state().zones.list(ZoneLocation::Hand(lk::P0)).len(), 4);
}
