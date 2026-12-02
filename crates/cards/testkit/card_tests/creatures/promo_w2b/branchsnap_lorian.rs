//! `crates/cards/sets/2003/src/lgn/branchsnap_lorian.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn branchsnap_lorian() -> CardIndex {
    card_index("e09b24a0-675b-4c64-ac44-74ddf109598a")
}

/// Branchsnap Lorian ({1}{G}{G} 4/1 Beast, Trample, Morph {G}):
/// casts face down as a 2/2 for {3} without trample, then flips face up for
/// {G} to become a 4/1 with trample and deal 3 trample damage over a 1/1 blocker.
#[test]
fn branchsnap_lorian_morphs_and_tramples_for_excess_damage() {
    let mut e = lk::game(
        SEED,
        &[],
        &[index::MERFOLK_OF_THE_PEARL_TRIDENT],
        &[branchsnap_lorian()],
        &[],
    );
    let merfolk = lk::obj(&e, lk::P1, index::MERFOLK_OF_THE_PEARL_TRIDENT);

    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 3)]);
    cast_with_floating(&mut e, lk::P0, branchsnap_lorian());
    if let Pending::ChooseCastMode { options, .. } = e.pending().clone() {
        let morph = options
            .iter()
            .position(|o| matches!(o.kind, CastModeKind::Disguise))
            .expect("morph cast offered");
        e.apply(lk::P0, PlayerAction::ChooseMode(morph)).unwrap();
    }
    lk::settle(&mut e);

    let lorian = lk::obj(&e, lk::P0, branchsnap_lorian());
    assert!(
        e.state()
            .object(lorian)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e, lorian), (2, 2));
    assert!(!keywords(&e, lorian).contains(KeywordSet::TRAMPLE));

    // Next turn, attack face down, get blocked by 1/1 Merfolk, then flip face up for {G}.
    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);
    let _ = lk::attack(&mut e, &[lorian]);
    lk::block(&mut e, &[(merfolk, lorian)]);

    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 1)]);
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: lorian,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .unwrap();
    assert!(
        !e.state()
            .object(lorian)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e, lorian), (4, 1));
    assert!(keywords(&e, lorian).contains(KeywordSet::TRAMPLE));

    lk::through_combat(&mut e);
    assert!(in_graveyard(&e, lk::P1, index::MERFOLK_OF_THE_PEARL_TRIDENT).is_some());
    assert!(in_graveyard(&e, lk::P0, branchsnap_lorian()).is_some());
    assert_eq!(
        lk::life(&e, lk::P1),
        17,
        "4/1 Trample assigned 1 lethal to 1/1 blocker and 3 excess to defending player"
    );
}
