//! `cards/creatures/promo_w4/juniper_order_ranger.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn juniper_order_ranger() -> CardIndex {
    card_index("18ca77c9-e7d2-4afc-a72b-98772578fad7")
}

#[test]
fn the_ranger_gets_both_counters_even_when_the_bear_leaves_in_response() {
    use baylee_core::{generated::index, preset::RULES_REVISION};

    for (revision, expected) in [(RULES_REVISION, 1), (8, 2)] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[juniper_order_ranger()],
            &[],
            &[grizzly_bears(), index::CLOUDSHIFT],
            &[],
        );
        let ranger = lk::obj(&e, lk::P0, juniper_order_ranger());
        let bear = in_hand(&e, lk::P0, grizzly_bears()).unwrap();
        lk::float(&mut e, lk::P0, &[(ManaColor::Green, 2)]);
        counter_trigger::enter(&mut e, bear);
        let trigger = counter_trigger::blink(&mut e, ranger, bear);
        counter_trigger::resolve(&mut e, trigger);
        assert_eq!(counters_on(&e, ranger, CounterKind::P1P1), 2);
        assert_eq!(counters_on(&e, bear, CounterKind::P1P1), expected);
    }
}

/// Juniper Order Ranger ({3}{G}{W} 2/4 Human Knight Ranger):
/// "Whenever another creature you control enters, put a +1/+1 counter on that
/// creature and a +1/+1 counter on this creature."
#[test]
fn juniper_order_ranger_puts_counters_on_both_itself_and_your_entering_creature() {
    let mut e = lk::game(
        SEED,
        &[juniper_order_ranger()],
        &[],
        &[grizzly_bears()],
        &[grizzly_bears()],
    );
    let ranger = lk::obj(&e, lk::P0, juniper_order_ranger());
    assert_eq!(pt(&e, ranger), (2, 4));

    // Your creature enters -> +1/+1 on entering Bear and +1/+1 on Ranger.
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Colorless, 1), (ManaColor::Green, 1)],
    );
    cast_with_floating(&mut e, lk::P0, grizzly_bears());
    lk::settle(&mut e);
    let my_bear = lk::obj(&e, lk::P0, grizzly_bears());
    assert_eq!(counters_on(&e, my_bear, CounterKind::P1P1), 1);
    assert_eq!(pt(&e, my_bear), (3, 3));
    assert_eq!(counters_on(&e, ranger, CounterKind::P1P1), 1);
    assert_eq!(pt(&e, ranger), (3, 5));

    // Opponent's creature entering does not trigger Ranger.
    reach_their_main_phase(&mut e, lk::P1);
    lk::float(
        &mut e,
        lk::P1,
        &[(ManaColor::Colorless, 1), (ManaColor::Green, 1)],
    );
    cast_with_floating(&mut e, lk::P1, grizzly_bears());
    lk::settle(&mut e);
    let opp_bear = lk::obj(&e, lk::P1, grizzly_bears());
    assert_eq!(counters_on(&e, opp_bear, CounterKind::P1P1), 0);
    assert_eq!(counters_on(&e, ranger, CounterKind::P1P1), 1);
}
