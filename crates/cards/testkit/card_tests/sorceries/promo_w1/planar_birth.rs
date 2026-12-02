//! `crates/cards/sets/1998/src/usg/planar_birth.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index;

fn planar_birth() -> CardIndex {
    card_index("7a9d13b3-3823-463a-acd9-8b7a9d5e121f")
}

/// Planar Birth ({1}{W}) returns all basic land cards from every graveyard to
/// the battlefield tapped under their owners' control, leaving nonbasic lands
/// (even ones with basic land subtypes) and nonland cards in graveyards.
#[test]
fn planar_birth_returns_only_basic_lands_from_all_graveyards_tapped_under_owners() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(4027, forest())
        .battlefield(0, &[plains(), plains()])
        .hand(
            0,
            &[planar_birth(), island(), badlands(), index::GRIZZLY_BEARS],
        )
        .hand(1, &[swamp(), irrigated_farmland(), sol_ring()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let p0_island = hand_to_graveyard(&mut engine, p0, island());
    let _p0_badlands = hand_to_graveyard(&mut engine, p0, badlands());
    let _p0_bears = hand_to_graveyard(&mut engine, p0, index::GRIZZLY_BEARS);
    let p1_swamp = hand_to_graveyard(&mut engine, p1, swamp());
    let _p1_farmland = hand_to_graveyard(&mut engine, p1, irrigated_farmland());
    let _p1_ring = hand_to_graveyard(&mut engine, p1, sol_ring());

    cast_from_hand(&mut engine, p0, planar_birth());
    pass_until(&mut engine, |e| at_rest(e, p0));

    assert_eq!(on_battlefield(&engine, p0, island()), Some(p0_island));
    assert!(
        is_tapped(&engine, p0_island),
        "returned basic land enters tapped"
    );
    assert_eq!(on_battlefield(&engine, p1, swamp()), Some(p1_swamp));
    assert!(
        is_tapped(&engine, p1_swamp),
        "opponent's returned basic land enters tapped under its owner's control"
    );

    assert!(
        in_graveyard(&engine, p0, badlands()).is_some(),
        "nonbasic dual land stays in graveyard"
    );
    assert!(
        in_graveyard(&engine, p1, irrigated_farmland()).is_some(),
        "nonbasic Plains Island stays in graveyard"
    );
    assert!(in_graveyard(&engine, p0, index::GRIZZLY_BEARS).is_some());
    assert!(in_graveyard(&engine, p1, sol_ring()).is_some());
    assert!(in_graveyard(&engine, p0, planar_birth()).is_some());
}
