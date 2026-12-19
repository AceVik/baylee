//! `instants/mv_2/vengeant_earth.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn vengeant_earth() -> CardIndex {
    card_index("237b8528-a199-45f4-8efc-96d67119f738")
}

/// "Target creature or land you control becomes a 4/4 Elemental creature with
/// haste in addition to its other types until end of turn. It must be blocked
/// this turn if able.": a creature keeps its types, a land stays a land.
#[test]
fn vengeant_earth_turns_a_creature_or_a_land_into_a_wanted_elemental() {
    for at_land in [true, false] {
        let mut e = lk::game_now(
            SEED,
            &[index::FOREST, index::GRIZZLY_BEARS, index::HILL_GIANT],
            &[index::WALL_OF_STONE, index::MOUNTAIN],
            &[vengeant_earth()],
            &[],
        );
        let land = lk::obj(&e, P0, index::FOREST);
        let bears = lk::obj(&e, P0, index::GRIZZLY_BEARS);
        let giant = lk::obj(&e, P0, index::HILL_GIANT);
        let wall = lk::obj(&e, P1, index::WALL_OF_STONE);
        lk::float(
            &mut e,
            P0,
            &[(ManaColor::Green, 1), (ManaColor::Colorless, 1)],
        );
        cast_with_floating(&mut e, P0, vengeant_earth());
        let Pending::ChooseTargets { mut options, .. } = e.pending().clone() else {
            panic!("a target was expected, got {:?}", e.pending());
        };
        options.sort_unstable();
        let mut yours = vec![land, bears, giant];
        yours.sort_unstable();
        assert_eq!(options, yours, "\"creature or land you control\"");
        let target = if at_land { land } else { bears };
        lk::aim(&mut e, &[target], &[]);
        lk::settle(&mut e);

        let now = e.state().object(target).unwrap().characteristics().clone();
        assert!(now.types.contains(TypeSet::CREATURE));
        assert_eq!(now.types.contains(TypeSet::LAND), at_land);
        use baylee_core::generated::subtypes::creature::{BEAR, ELEMENTAL};
        assert!(now.subtypes.contains(ELEMENTAL));
        assert_eq!(now.subtypes.contains(BEAR), !at_land);
        assert_eq!(pt(&e, target), (4, 4));
        assert!(keywords(&e, target).contains(KeywordSet::HASTE));
        lk::must_be_blocked(&mut e, target, giant, wall);
    }
}
