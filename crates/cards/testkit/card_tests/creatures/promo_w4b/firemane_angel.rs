//! `crates/cards/sets/2005/src/rav/firemane_angel.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn firemane_angel() -> CardIndex {
    card_index("837e4452-3002-41e3-890b-3d54b469e7b9")
}

/// Firemane Angel ({3}{R}{W}{W} 4/3 Angel):
/// "Flying, first strike."
/// "At the beginning of your upkeep, if Firemane Angel is in your graveyard or
/// on the battlefield, you may gain 1 life."
/// "{6}{R}{R}{W}{W}: Return this card from your graveyard to the battlefield.
/// Activate only during your upkeep."
#[test]
fn firemane_angel_gains_life_on_battlefield_upkeep_and_fights_with_flying_first_strike() {
    let mut e = Duel::new(SEED, plains())
        .battlefield(0, &[firemane_angel()])
        .battlefield(1, &[index::WIND_DRAKE])
        .start();
    keep_mulligans(&mut e);

    // Turn 1 upkeep trigger from battlefield -> accept to gain 1 life.
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    reach_main_phase(&mut e, lk::P0);
    assert_eq!(lk::life(&e, lk::P0), 21);

    // Flying + First strike kills blocking 2/2 Wind Drake taking 0 damage.
    let angel = lk::obj(&e, lk::P0, firemane_angel());
    let drake = lk::obj(&e, lk::P1, index::WIND_DRAKE);
    let offer = lk::attack(&mut e, &[angel]);
    assert!(lk::may_block(&offer, drake, angel));
    lk::block(&mut e, &[(drake, angel)]);
    lk::through_combat(&mut e);
    assert_eq!(lk::zone_of(&e, drake), Zone::Graveyard);
    assert_eq!(lk::damage_on(&e, angel), 0);
}

#[test]
fn firemane_angel_gains_life_and_reanimates_from_graveyard_only_during_upkeep() {
    let mut e = lk::game(SEED, &[], &[], &[firemane_angel()], &[]);
    let angel = in_hand(&e, lk::P0, firemane_angel()).unwrap();
    bury(&mut e, &[angel]);

    // Main phase: graveyard reanimation ability 2 is NOT offered outside your upkeep.
    lk::float(
        &mut e,
        lk::P0,
        &[
            (ManaColor::Red, 2),
            (ManaColor::White, 2),
            (ManaColor::Colorless, 6),
        ],
    );
    assert!(
        !lk::offered(&e, firemane_angel(), lk::P0, 2),
        "reanimation activates only during your upkeep"
    );

    // Advance to P0's next upkeep -> graveyard trigger gains 1 life, then reanimate in upkeep.
    pass_until(&mut e, |e| e.state().turn.active == lk::P1);
    pass_until(&mut e, |e| {
        e.state().turn.active == lk::P0 && matches!(e.pending(), Pending::YesNo { .. })
    });
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);
    assert_eq!(
        lk::life(&e, lk::P0),
        21,
        "gained 1 life from graveyard upkeep"
    );
    assert_eq!(e.state().turn.step, Step::Upkeep);

    lk::float(
        &mut e,
        lk::P0,
        &[
            (ManaColor::Red, 2),
            (ManaColor::White, 2),
            (ManaColor::Colorless, 6),
        ],
    );
    lk::use_ability(&mut e, lk::P0, firemane_angel(), 2, &[], &[]);
    assert_eq!(
        lk::zone_of(&e, angel),
        Zone::Battlefield,
        "returned from graveyard to battlefield during upkeep"
    );
}
