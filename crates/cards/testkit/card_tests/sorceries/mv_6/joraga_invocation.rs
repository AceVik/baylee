//! `sorceries/mv_6/joraga_invocation.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn joraga_invocation() -> CardIndex {
    card_index("216d3eed-cb07-40c5-869a-962e074e757d")
}

/// "Each creature you control gets +3/+3 until end of turn and must be blocked
/// this turn if able.": two attackers, so one blocker satisfies either and two
/// blockers must split up.
#[test]
fn joraga_invocation_makes_each_of_your_creatures_larger_and_wanted() {
    let mut e = lk::game_now(
        SEED,
        &[index::GRIZZLY_BEARS, index::HILL_GIANT],
        &[index::WALL_OF_STONE, index::WALL_OF_WOOD],
        &[joraga_invocation()],
        &[],
    );
    let bears = lk::obj(&e, P0, index::GRIZZLY_BEARS);
    let giant = lk::obj(&e, P0, index::HILL_GIANT);
    let stone = lk::obj(&e, P1, index::WALL_OF_STONE);
    let wood = lk::obj(&e, P1, index::WALL_OF_WOOD);
    lk::float(
        &mut e,
        P0,
        &[(ManaColor::Green, 2), (ManaColor::Colorless, 4)],
    );
    lk::cast_at(&mut e, P0, joraga_invocation(), &[], &[]);
    assert_eq!(pt(&e, bears), (5, 5));
    assert_eq!(pt(&e, giant), (6, 6));
    assert_eq!(pt(&e, wood), (0, 3), "\"you control\"");

    lk::attack(&mut e, &[bears, giant]);
    for too_few in [
        vec![],
        vec![(stone, bears)],
        vec![(stone, giant), (wood, giant)],
    ] {
        assert!(
            e.apply(P1, PlayerAction::DeclareBlockers { blockers: too_few })
                .is_err(),
            "both must be blocked, and two creatures are able"
        );
    }
    lk::block(&mut e, &[(stone, bears), (wood, giant)]);
}
