//! `cards/instants/promo_w1b/krosan_reclamation.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};

fn krosan_reclamation() -> CardIndex {
    card_index("e69252a6-8c27-4af9-8cbe-11eb416a6a46")
}

#[test]
fn krosan_reclamation_shuffles_up_to_two_cards_from_targets_graveyard() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[],
        &[krosan_reclamation(), grizzly_bears()],
        &[forest(), island(), mountain()],
    );
    let my_bears = hand_to_graveyard(&mut engine, lk::P0, grizzly_bears());
    let p1_forest = hand_to_graveyard(&mut engine, lk::P1, forest());
    let p1_island = hand_to_graveyard(&mut engine, lk::P1, island());
    let p1_mountain = hand_to_graveyard(&mut engine, lk::P1, mountain());
    let p1_lib_before = kit::library_of(&engine, lk::P1).len();

    lk::float(&mut engine, lk::P0, &[(ManaColor::Green, 2)]);
    cast_with_floating(&mut engine, lk::P0, krosan_reclamation());
    engine
        .apply(lk::P0, PlayerAction::ChoosePlayer(lk::P1))
        .unwrap();

    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected graveyard card targets");
    };
    assert!(options.contains(&p1_forest));
    assert!(options.contains(&p1_island));
    assert!(options.contains(&p1_mountain));
    assert!(!options.contains(&my_bears));
    lk::aim(&mut engine, &[p1_forest, p1_island], &[]);
    lk::settle(&mut engine);

    assert_eq!(kit::zone_of(&engine, p1_forest), Zone::Library);
    assert_eq!(kit::zone_of(&engine, p1_island), Zone::Library);
    assert_eq!(kit::library_of(&engine, lk::P1).len(), p1_lib_before + 2);
    assert_eq!(kit::graveyard_of(&engine, lk::P1), vec![p1_mountain]);
    assert!(in_graveyard(&engine, lk::P0, grizzly_bears()).is_some());
}

#[test]
fn krosan_reclamation_allows_zero_targets_and_flashback_exiles() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[],
        &[krosan_reclamation(), grizzly_bears()],
        &[],
    );
    let my_bears = hand_to_graveyard(&mut engine, lk::P0, grizzly_bears());
    let rec_id = in_hand(&engine, lk::P0, krosan_reclamation()).unwrap();
    let p0_lib_before = kit::library_of(&engine, lk::P0).len();

    // First cast from hand choosing 0 graveyard cards.
    lk::float(&mut engine, lk::P0, &[(ManaColor::Green, 2)]);
    cast_with_floating(&mut engine, lk::P0, krosan_reclamation());
    engine
        .apply(lk::P0, PlayerAction::ChoosePlayer(lk::P0))
        .unwrap();
    if matches!(engine.pending(), Pending::ChooseTargets { .. }) {
        lk::aim(&mut engine, &[], &[]);
    }
    lk::settle(&mut engine);
    assert_eq!(kit::zone_of(&engine, rec_id), Zone::Graveyard);
    assert!(in_graveyard(&engine, lk::P0, grizzly_bears()).is_some());

    // Flashback from graveyard returning Grizzly Bears and exiling Krosan Reclamation.
    lk::float(&mut engine, lk::P0, &[(ManaColor::Green, 2)]);
    engine
        .apply(lk::P0, PlayerAction::CastSpell { card: rec_id })
        .unwrap();
    if matches!(engine.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&engine, CastModeKind::Flashback);
        engine
            .apply(lk::P0, PlayerAction::ChooseMode(slot))
            .unwrap();
    }
    engine
        .apply(lk::P0, PlayerAction::ChoosePlayer(lk::P0))
        .unwrap();
    lk::aim(&mut engine, &[my_bears], &[]);
    lk::settle(&mut engine);

    assert_eq!(kit::zone_of(&engine, my_bears), Zone::Library);
    assert_eq!(kit::library_of(&engine, lk::P0).len(), p0_lib_before + 1);
    assert_eq!(kit::zone_of(&engine, rec_id), Zone::Exile);
}
