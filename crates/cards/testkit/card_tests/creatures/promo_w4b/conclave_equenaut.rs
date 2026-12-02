//! `crates/cards/sets/2005/src/rav/conclave_equenaut.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn conclave_equenaut() -> CardIndex {
    card_index("4127794b-84d1-4efb-b0e9-543a02b07fa8")
}

/// Conclave Equenaut ({4}{W}{W} 3/3 Human Soldier):
/// "Convoke. Flying."
#[test]
fn conclave_equenaut_convokes_and_flies_over_ground_blockers() {
    let mut e = lk::game(
        SEED,
        &[index::SAVANNAH_LIONS, index::GRIZZLY_BEARS],
        &[index::GRIZZLY_BEARS],
        &[conclave_equenaut()],
        &[],
    );
    let lions = lk::obj(&e, lk::P0, index::SAVANNAH_LIONS);
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    let their_bears = lk::obj(&e, lk::P1, index::GRIZZLY_BEARS);

    // Float {3}{W} — short {1}{W}, paid by convoking Lions ({W}) and Bears ({1}).
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::White, 1), (ManaColor::Colorless, 3)],
    );
    cast_with_floating(&mut e, lk::P0, conclave_equenaut());
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("expected convoke prompt, got {:?}", e.pending());
    };
    assert!(options.contains(&lions) && options.contains(&bears));
    lk::aim(&mut e, &[lions, bears], &[]);
    lk::settle(&mut e);

    assert!(lk::tapped(&e, lions) && lk::tapped(&e, bears));
    let equenaut = lk::obj(&e, lk::P0, conclave_equenaut());
    assert_eq!(pt(&e, equenaut), (3, 3));

    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);
    let offer = lk::attack(&mut e, &[equenaut]);
    assert!(!lk::may_block(&offer, their_bears, equenaut));
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 17);
}
