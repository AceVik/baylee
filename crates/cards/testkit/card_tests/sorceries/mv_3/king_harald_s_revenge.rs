//! `sorceries/mv_3/king_harald_s_revenge.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn king_harald_s_revenge() -> CardIndex {
    card_index("bc781549-7b2b-440b-93ae-69677acdfdad")
}

/// "Until end of turn, target creature gets +1/+1 for each creature you control
/// and gains trample. It must be blocked this turn if able.": your creatures,
/// counted as it resolves.
#[test]
fn king_harald_s_revenge_counts_your_creatures_once_and_forces_a_block() {
    let mut e = lk::game_now(
        SEED,
        &[
            index::GRIZZLY_BEARS,
            index::HILL_GIANT,
            index::LLANOWAR_ELVES,
        ],
        &[index::WALL_OF_STONE, index::HILL_GIANT],
        &[king_harald_s_revenge()],
        &[],
    );
    let bears = lk::obj(&e, P0, index::GRIZZLY_BEARS);
    let giant = lk::obj(&e, P0, index::HILL_GIANT);
    let elves = lk::obj(&e, P0, index::LLANOWAR_ELVES);
    let wall = lk::obj(&e, P1, index::WALL_OF_STONE);
    lk::float(
        &mut e,
        P0,
        &[(ManaColor::Green, 1), (ManaColor::Colorless, 2)],
    );
    lk::cast_at(&mut e, P0, king_harald_s_revenge(), &[bears], &[]);
    assert_eq!(pt(&e, bears), (5, 5), "three creatures of yours");
    assert!(keywords(&e, bears).contains(KeywordSet::TRAMPLE));
    kill(&mut e, elves);
    assert_eq!(pt(&e, bears), (5, 5), "the bonus was counted once");
    lk::must_be_blocked(&mut e, bears, giant, wall);
}
