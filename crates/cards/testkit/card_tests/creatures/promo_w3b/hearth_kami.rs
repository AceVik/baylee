//! `crates/cards/sets/2004/src/chk/hearth_kami.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn hearth_kami() -> CardIndex {
    card_index("2496424b-2312-40d9-acbf-e22272d90bad")
}

/// Hearth Kami ({1}{R} 2/1 Spirit):
/// "{X}, Sacrifice this creature: Destroy target artifact with mana value X."
#[test]
fn hearth_kami_sacrifices_with_x_to_destroy_matching_mv_artifact() {
    let mut e = lk::game(
        SEED,
        &[hearth_kami()],
        &[index::MEMNITE, sol_ring(), darksteel_pendant()],
        &[],
        &[],
    );
    let kami = lk::obj(&e, lk::P0, hearth_kami());
    let memnite = lk::obj(&e, lk::P1, index::MEMNITE);
    let ring = lk::obj(&e, lk::P1, sol_ring());
    let pendant = lk::obj(&e, lk::P1, darksteel_pendant());

    // Float {1} and choose X = 1 -> only the MV 1 Sol Ring is a legal target.
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 1)]);
    activate(&mut e, lk::P0, hearth_kami(), 0);
    assert!(matches!(e.pending(), Pending::ChooseNumber { .. }));
    e.apply(lk::P0, PlayerAction::ChooseNumber(1)).unwrap();

    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert!(options.contains(&ring), "MV 1 matches X = 1");
    assert!(!options.contains(&memnite), "MV 0 does not match X = 1");
    assert!(!options.contains(&pendant), "MV 2 does not match X = 1");

    lk::aim(&mut e, &[ring], &[]);
    lk::settle(&mut e);

    assert_eq!(lk::zone_of(&e, kami), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, ring), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, memnite), Zone::Battlefield);
}
