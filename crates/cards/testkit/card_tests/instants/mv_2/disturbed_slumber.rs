//! `instants/mv_2/disturbed_slumber.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn disturbed_slumber() -> CardIndex {
    card_index("6a381297-ebce-403c-b1dc-b7405fa6902c")
}

/// "Until end of turn, target land you control becomes a 4/4 Dinosaur creature
/// with reach and haste. It's still a land. It must be blocked this turn if
/// able."
#[test]
fn disturbed_slumber_animates_a_land_that_must_be_blocked() {
    let mut e = lk::game_now(
        SEED,
        &[index::FOREST, index::HILL_GIANT],
        &[index::WALL_OF_STONE, index::MOUNTAIN],
        &[disturbed_slumber()],
        &[],
    );
    let land = lk::obj(&e, P0, index::FOREST);
    let giant = lk::obj(&e, P0, index::HILL_GIANT);
    let wall = lk::obj(&e, P1, index::WALL_OF_STONE);
    lk::float(
        &mut e,
        P0,
        &[(ManaColor::Green, 1), (ManaColor::Colorless, 1)],
    );
    cast_with_floating(&mut e, P0, disturbed_slumber());
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("a target was expected, got {:?}", e.pending());
    };
    assert_eq!(options, [land], "\"land you control\"");
    lk::aim(&mut e, &[land], &[]);
    lk::settle(&mut e);

    let now = e.state().object(land).unwrap().characteristics().clone();
    assert!(now.types.contains(TypeSet::LAND.union(TypeSet::CREATURE)));
    assert!(
        now.subtypes
            .contains(baylee_core::generated::subtypes::creature::DINOSAUR)
    );
    assert_eq!(pt(&e, land), (4, 4));
    assert!(keywords(&e, land).contains(KeywordSet::REACH.union(KeywordSet::HASTE)));
    lk::must_be_blocked(&mut e, land, giant, wall);
}
