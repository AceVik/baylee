//! `sets/2013/src/gtc/biomass_mutation.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn biomass_mutation() -> CardIndex {
    card_index("2dbe8aaa-2e34-4552-8da7-cf8ecbbaa7b6")
}

/// Biomass Mutation (`2dbe8aaa-2e34-4552-8da7-cf8ecbbaa7b6`) — {X}{G/U}{G/U} Instant:
/// "Creatures you control have base power and toughness X/X until end of turn."
#[test]
fn biomass_mutation_sets_base_pt_of_your_creatures_to_x_until_end_of_turn() {
    let mut e = lk::game(
        SEED,
        &[index::LLANOWAR_ELVES, index::GRIZZLY_BEARS],
        &[index::HILL_GIANT],
        &[biomass_mutation()],
        &[],
    );
    let elves = lk::obj(&e, P0, index::LLANOWAR_ELVES);
    let bears = lk::obj(&e, P0, index::GRIZZLY_BEARS);
    let giant = lk::obj(&e, P1, index::HILL_GIANT);

    lk::float(&mut e, P0, &[(ManaColor::Green, 2), (ManaColor::Blue, 4)]);
    lk::cast_modal(&mut e, P0, biomass_mutation(), 0, 4, &[], &[]);

    for id in [elves, bears] {
        let c = e.state().object(id).unwrap().characteristics();
        assert_eq!((c.power, c.toughness), (Some(4), Some(4)));
    }
    let gc = e.state().object(giant).unwrap().characteristics();
    assert_eq!(
        (gc.power, gc.toughness),
        (Some(3), Some(3)),
        "opponent creature unaffected"
    );

    reach_their_main_phase(&mut e, P1);
    let ec = e.state().object(elves).unwrap().characteristics();
    assert_eq!(
        (ec.power, ec.toughness),
        (Some(1), Some(1)),
        "reverts at cleanup"
    );
}
