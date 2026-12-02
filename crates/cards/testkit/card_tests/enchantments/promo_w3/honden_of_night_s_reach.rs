//! `cards/2004/src/chk/honden_of_night_s_reach.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn honden_of_night_s_reach() -> CardIndex {
    card_index("3776d11b-18fb-4451-a8f8-bda4c7c23776")
}

fn honden_of_cleansing_fire() -> CardIndex {
    card_index("15ee7e1d-b13e-4fd0-bc41-345b6ed34f53")
}

/// `Honden of Night's Reach` ({3}{B}, Legendary Shrine):
/// At the beginning of your upkeep, target opponent discards a card for each
/// Shrine you control (opponent's Shrines ignored).
#[test]
fn honden_of_night_s_reach_makes_target_opponent_discard_per_shrine() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[honden_of_night_s_reach(), honden_of_cleansing_fire()])
        .battlefield(1, &[honden_of_night_s_reach()])
        .hand(1, &[forest(), island(), mountain()])
        .start();
    keep_mulligans(&mut engine);

    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseTargets { player, .. } if *player == p0),
    );
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseCards { player, .. } if *player == p1),
    );
    let Pending::ChooseCards {
        options, min, max, ..
    } = engine.pending().clone()
    else {
        unreachable!()
    };
    // equalize asks for cards to KEEP: 3 in hand - 2 discarded = keep 1.
    assert_eq!((min, max), (1, 1));
    engine
        .apply(
            p1,
            PlayerAction::ChooseObjects {
                objects: options[..1].to_vec(),
            },
        )
        .unwrap();
    reach_main_phase(&mut engine, p0);

    // P1 started with 3 cards and discarded 2 (1 card left in hand).
    assert_eq!(engine.state().zones.list(ZoneLocation::Hand(p1)).len(), 1);
}
