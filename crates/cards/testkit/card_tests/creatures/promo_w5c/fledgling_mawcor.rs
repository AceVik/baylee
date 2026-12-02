//! `cards/sets/2006/src/tsp/fledgling_mawcor.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn fledgling_mawcor() -> CardIndex {
    card_index("195f4bda-a5b9-4ac7-aa32-9ae5e5b0d374")
}

#[test]
fn fledgling_mawcor_morphs_face_up_and_taps_to_deal_one_damage() {
    let mut e = lk::game(
        SEED,
        &[island(), island(), island()],
        &[llanowar_elves()],
        &[fledgling_mawcor()],
        &[],
    );
    cast_from_hand(&mut e, lk::P0, fledgling_mawcor());
    let slot = choose_cast_kind(&e, CastModeKind::Disguise);
    e.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
    lk::settle(&mut e);
    let mawcor = lk::obj(&e, lk::P0, fledgling_mawcor());
    assert_eq!(pt(&e, mawcor), (2, 2));
    assert!(!keywords(&e, mawcor).contains(KeywordSet::FLYING));

    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);

    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 2)]);
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: mawcor,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .unwrap();
    assert_eq!(pt(&e, mawcor), (2, 2));
    assert!(keywords(&e, mawcor).contains(KeywordSet::FLYING));

    let elf = lk::obj(&e, lk::P1, llanowar_elves());
    lk::use_ability(&mut e, lk::P0, fledgling_mawcor(), 0, &[elf], &[]);
    assert!(lk::tapped(&e, mawcor));
    assert!(in_graveyard(&e, lk::P1, llanowar_elves()).is_some());
}
