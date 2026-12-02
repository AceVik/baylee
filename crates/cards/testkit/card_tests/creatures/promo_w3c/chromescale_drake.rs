//! Chromescale Drake — {6}{U}{U}{U} — Creature — Drake (3/4)
//! "Affinity for artifacts; Flying; When this creature enters, reveal the top three cards
//! of your library. Put all artifact cards revealed this way into your hand and the rest
//! into your graveyard."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn chromescale_drake() -> CardIndex {
    card_index("534eb5bd-1eb0-4a12-8e98-e964495aa7e9")
}

fn iron_myr() -> CardIndex {
    card_index("6c5cbab6-ee27-46f5-97a7-df85698d1e9f")
}

fn welding_jar() -> CardIndex {
    card_index("e4a6c421-bef1-4360-a2dc-ae9c61d86b2f")
}

fn ornithopter() -> CardIndex {
    card_index("a3a98bc9-caa0-49b7-951c-fe4e4f54e4ba")
}

#[test]
fn chromescale_drake_has_affinity_flying_and_sorts_artifacts_to_hand_rest_to_graveyard() {
    let mut e = lk::game(
        6,
        &[sol_ring(), iron_myr(), welding_jar()],
        &[],
        &[chromescale_drake(), ornithopter(), welding_jar(), plains()],
        &[],
    );
    hand_to_library_top(&mut e, lk::P0, plains());
    hand_to_library_top(&mut e, lk::P0, welding_jar());
    hand_to_library_top(&mut e, lk::P0, ornithopter());

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Blue, 3), (ManaColor::Colorless, 2)],
    );
    assert!(!lk::castable(&e, lk::P0, chromescale_drake()));
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 1)]);
    assert!(lk::castable(&e, lk::P0, chromescale_drake()));

    cast_with_floating(&mut e, lk::P0, chromescale_drake());
    lk::settle(&mut e);

    let drake = lk::obj(&e, lk::P0, chromescale_drake());
    assert_eq!(pt(&e, drake), (3, 4));
    assert!(keywords(&e, drake).contains(KeywordSet::FLYING));
    assert!(in_hand(&e, lk::P0, ornithopter()).is_some());
    assert!(in_hand(&e, lk::P0, welding_jar()).is_some());
    assert!(in_graveyard(&e, lk::P0, plains()).is_some());
}
