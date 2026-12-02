//! Behavioral tests for Ballyrush Banneret.

#[allow(clippy::wildcard_imports)]
use super::*;

fn ballyrush_banneret() -> CardIndex {
    card_index("0ad27d0e-b6c3-4c3f-a389-285d889b6a65")
}

fn burrenton_bombardier() -> CardIndex {
    card_index("13ec2390-e08a-4645-99e9-bac7e41917bb")
}

#[test]
fn ballyrush_banneret_reduces_kithkin_soldier_cost_but_not_other_creatures() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[ballyrush_banneret(), plains(), mountain()])
        .hand(0, &[burrenton_bombardier(), gray_ogre()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    tap_all_mana(&mut engine, p0);
    let bombardier = in_hand(&engine, p0, burrenton_bombardier()).expect("bombardier in hand");
    let ogre = in_hand(&engine, p0, gray_ogre()).expect("ogre in hand");
    let legal = priority_offer(&engine);

    // {2}{W} Kithkin Soldier is castable for {1}{W}, while {2}{R} Ogre still needs {2}{R}.
    assert!(legal.castable.contains(&bombardier));
    assert!(!legal.castable.contains(&ogre));

    cast_with_floating(&mut engine, p0, burrenton_bombardier());
    pass_until(&mut engine, stack_is_empty);
    assert!(on_battlefield(&engine, p0, burrenton_bombardier()).is_some());
}

#[test]
fn ballyrush_banneret_reduction_does_not_apply_to_opponent() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[ballyrush_banneret()])
        .battlefield(1, &[plains(), island()])
        .hand(1, &[burrenton_bombardier()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);
    reach_their_main_phase(&mut engine, p1);

    tap_all_mana(&mut engine, p1);
    let opp_kithkin = in_hand(&engine, p1, burrenton_bombardier()).expect("opp kithkin in hand");
    assert!(!priority_offer(&engine).castable.contains(&opp_kithkin));
}
