//! `ruxa_patient_professor.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// A creature card with no abilities comes back, one that flies does not; and
/// a creature with no abilities hits the player through a blocker.
#[test]
fn plain_creatures_are_taught_well() {
    let ruxa = card_index("d760f2f0-6653-47c4-bd7b-aab2f398ddf2");
    let (bears, lions, angel) = (
        index::GRIZZLY_BEARS,
        index::SAVANNAH_LIONS,
        index::SERRA_ANGEL,
    );
    let wall = index::WALL_OF_STONE;
    let mut e = lk::game_now(SEED, &[bears], &[wall], &[ruxa, lions, angel], &[]);
    let plain = lk::into_graveyard(&mut e, P0, lions);
    let flying = lk::into_graveyard(&mut e, P0, angel);
    lk::float(&mut e, P0, &[(ManaColor::Green, 4)]);
    cast_with_floating(&mut e, P0, ruxa);
    lk::go_on(&mut e);
    let Pending::ChooseTargets { options, .. } = e.pending() else {
        panic!("which card comes back, got {:?}", e.pending());
    };
    assert_eq!(*options, [plain]);
    lk::aim(&mut e, &[plain], &[]);
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, plain), Zone::Hand);
    assert_eq!(lk::zone_of(&e, flying), Zone::Graveyard);
    let (id, blocker) = (lk::obj(&e, P0, bears), lk::obj(&e, P1, wall));
    assert_eq!(pt(&e, id), (3, 3));
    lk::attack(&mut e, &[id]);
    lk::block(&mut e, &[(blocker, id)]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, P1), 17);
}
