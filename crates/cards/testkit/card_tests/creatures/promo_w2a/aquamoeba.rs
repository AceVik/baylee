//! `cards/creatures/promo_w2a/aquamoeba.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn aquamoeba() -> CardIndex {
    card_index("55de434c-0fb9-4127-81b6-47c1c0b088fe")
}

/// Aquamoeba ({1}{U} 1/3 Elemental Beast):
/// "Discard a card: Switch this creature's power and toughness until end of turn."
#[test]
fn aquamoeba_discards_to_switch_pt_until_end_of_turn() {
    let mut e = lk::game(SEED, &[aquamoeba()], &[], &[forest(), island()], &[]);
    let amoeba = lk::obj(&e, lk::P0, aquamoeba());
    assert_eq!(pt(&e, amoeba), (1, 3));

    let first = in_hand(&e, lk::P0, forest()).expect("forest in hand");
    activate(&mut e, lk::P0, aquamoeba(), 0);
    assert!(matches!(
        e.pending(),
        Pending::ChooseCards {
            prompt: ChoicePrompt::CostDiscard,
            ..
        }
    ));
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![first],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert_eq!(lk::zone_of(&e, first), Zone::Graveyard);
    assert_eq!(pt(&e, amoeba), (3, 1));

    // A second switch in the same turn flips 3/1 back to 1/3.
    let second = in_hand(&e, lk::P0, island()).expect("island in hand");
    activate(&mut e, lk::P0, aquamoeba(), 0);
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![second],
        },
    )
    .unwrap();
    lk::settle(&mut e);
    assert_eq!(pt(&e, amoeba), (1, 3));

    // Empty hand cannot pay the discard cost.
    assert!(!lk::offered(&e, aquamoeba(), lk::P0, 0));
}

#[test]
fn aquamoeba_switch_wears_off_at_end_of_turn() {
    let mut e = lk::game(SEED, &[aquamoeba()], &[], &[forest()], &[]);
    let amoeba = lk::obj(&e, lk::P0, aquamoeba());
    let card = in_hand(&e, lk::P0, forest()).expect("forest in hand");

    activate(&mut e, lk::P0, aquamoeba(), 0);
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![card],
        },
    )
    .unwrap();
    lk::settle(&mut e);
    assert_eq!(pt(&e, amoeba), (3, 1));

    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(pt(&e, amoeba), (1, 3), "switch expires at end of turn");
}
