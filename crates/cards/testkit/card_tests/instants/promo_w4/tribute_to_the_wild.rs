//! `cards/instants/mv_2/tribute_to_the_wild.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "ba0fc2ca-7084-454a-9d4e-5cbca945a7ca"
fn tribute_to_the_wild() -> CardIndex {
    card_index("ba0fc2ca-7084-454a-9d4e-5cbca945a7ca")
}

/// Tribute to the Wild (`{1}{G}`): each opponent chooses and sacrifices an
/// artifact or enchantment they control, leaving creatures and your own
/// artifacts untouched.
#[test]
fn tribute_to_the_wild_makes_opponent_sacrifice_artifact_or_enchantment() {
    let mut engine = lk::game(
        SEED,
        &[index::SOL_RING],
        &[
            index::SOL_RING,
            index::GLORIOUS_ANTHEM,
            index::GRIZZLY_BEARS,
        ],
        &[tribute_to_the_wild()],
        &[],
    );
    let my_ring = lk::obj(&engine, P0, index::SOL_RING);
    let opp_ring = lk::obj(&engine, P1, index::SOL_RING);
    let opp_anthem = lk::obj(&engine, P1, index::GLORIOUS_ANTHEM);
    let opp_bears = lk::obj(&engine, P1, index::GRIZZLY_BEARS);

    lk::float(&mut engine, P0, &[(ManaColor::Green, 2)]);
    cast_with_floating(&mut engine, P0, tribute_to_the_wild());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player, options, ..
    } = engine.pending().clone()
    else {
        panic!("expected P1 sacrifice choice, got {:?}", engine.pending());
    };
    assert_eq!(player, P1);
    assert!(options.contains(&opp_ring));
    assert!(options.contains(&opp_anthem));
    assert!(!options.contains(&opp_bears), "creature excluded");
    assert!(!options.contains(&my_ring), "caster's artifact excluded");

    engine
        .apply(
            P1,
            PlayerAction::ChooseObjects {
                objects: vec![opp_ring],
            },
        )
        .unwrap();
    lk::settle(&mut engine);

    assert_eq!(lk::zone_of(&engine, opp_ring), Zone::Graveyard);
    assert_eq!(lk::zone_of(&engine, opp_anthem), Zone::Battlefield);
    assert_eq!(lk::zone_of(&engine, my_ring), Zone::Battlefield);
}
