//! `instants/mv_2/elemental_uprising.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn elemental_uprising() -> CardIndex {
    card_index("d9d3f6fc-5087-451a-94b1-ffe1a5d30f5e")
}

/// "Target land you control becomes a 4/4 Elemental creature with haste until
/// end of turn. It's still a land. It must be blocked this turn if able."
#[test]
fn elemental_uprising_animates_a_land_that_must_be_blocked() {
    let mut e = lk::game_now(
        SEED,
        &[index::FOREST, index::HILL_GIANT],
        &[index::WALL_OF_STONE, index::MOUNTAIN],
        &[elemental_uprising()],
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
    cast_with_floating(&mut e, P0, elemental_uprising());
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
            .contains(baylee_core::generated::subtypes::creature::ELEMENTAL)
    );
    assert_eq!(pt(&e, land), (4, 4));
    assert!(keywords(&e, land).contains(KeywordSet::HASTE));
    lk::must_be_blocked(&mut e, land, giant, wall);

    pass_until(&mut e, |e| e.state().turn.active == P1);
    assert!(
        !e.state()
            .object(land)
            .unwrap()
            .characteristics()
            .types
            .contains(TypeSet::CREATURE),
        "until end of turn"
    );
}
