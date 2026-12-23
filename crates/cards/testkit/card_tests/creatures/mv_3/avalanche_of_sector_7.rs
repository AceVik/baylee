//! Avalanche of Sector 7: strong against machines, and they hurt.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

const AVALANCHE: CardIndex = index::AVALANCHE_OF_SECTOR_7;
const RING: CardIndex = index::SOL_RING;

/// "Avalanche of Sector 7's power is equal to the number of artifacts your
/// opponents control." "Whenever an opponent activates an ability of an
/// artifact they control, Avalanche of Sector 7 deals 1 damage to that
/// player": a mana ability is one, and your own artifact is none of theirs.
#[test]
fn their_artifacts_count_and_cost_a_life_to_use() {
    let mut e = kit::game_now(
        SEED,
        &[AVALANCHE, RING],
        &[RING, index::BONESPLITTER],
        &[],
        &[],
    );
    assert_eq!(pt(&e, kit::obj(&e, P0, AVALANCHE)), (2, 3));
    let (mine, theirs) = (kit::obj(&e, P0, RING), kit::obj(&e, P1, RING));
    e.apply(P0, PlayerAction::ActivateManaAbility { source: mine })
        .unwrap();
    kit::settle(&mut e);
    kit::next_main(&mut e, P1);
    assert_eq!((kit::life(&e, P0), kit::life(&e, P1)), (20, 20));
    e.apply(P1, PlayerAction::ActivateManaAbility { source: theirs })
        .unwrap();
    kit::settle(&mut e);
    assert_eq!((kit::life(&e, P0), kit::life(&e, P1)), (20, 19));
}
