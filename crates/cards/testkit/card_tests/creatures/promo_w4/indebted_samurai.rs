//! `cards/creatures/promo_w4/indebted_samurai.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn indebted_samurai() -> CardIndex {
    card_index("fee392d9-a961-4f41-81ba-ab1b87c931fa")
}

/// Indebted Samurai ({3}{W} 2/3 Human Samurai):
/// "Bushido 1 (Whenever this creature blocks or becomes blocked, it gets +1/+1
/// until end of turn.)"
/// "Whenever a Samurai you control dies, you may put a +1/+1 counter on this
/// creature."
#[test]
fn indebted_samurai_triggers_bushido_1_and_grows_when_your_samurai_dies() {
    let mut e = lk::game(
        SEED,
        &[indebted_samurai(), index::NEZUMI_BLADEBLESSER],
        &[grizzly_bears(), index::NEZUMI_BLADEBLESSER],
        &[lightning_bolt(), lightning_bolt()],
        &[],
    );
    let samurai = lk::obj(&e, lk::P0, indebted_samurai());
    let my_other = lk::obj(&e, lk::P0, index::NEZUMI_BLADEBLESSER);
    let opp_bear = lk::obj(&e, lk::P1, grizzly_bears());
    let opp_samurai = lk::obj(&e, lk::P1, index::NEZUMI_BLADEBLESSER);
    assert_eq!(pt(&e, samurai), (2, 3));

    // Opponent's Samurai dying does not trigger Indebted Samurai.
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 2)]);
    lk::cast_at(&mut e, lk::P0, lightning_bolt(), &[opp_samurai], &[]);
    assert_eq!(counters_on(&e, samurai, CounterKind::P1P1), 0);

    // Your Samurai dying triggers MayDo -> accept +1/+1 counter (now 3/4).
    cast_with_floating(&mut e, lk::P0, lightning_bolt());
    lk::aim(&mut e, &[my_other], &[]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);
    assert_eq!(counters_on(&e, samurai, CounterKind::P1P1), 1);
    assert_eq!(pt(&e, samurai), (3, 4));

    // Bushido 1: becoming blocked gives +1/+1 until EOT -> 4/5 beats 2/2 Bear easily.
    let _offer = lk::attack(&mut e, &[samurai]);
    lk::block(&mut e, &[(opp_bear, samurai)]);
    lk::through_combat(&mut e);
    assert_eq!(lk::zone_of(&e, opp_bear), Zone::Graveyard);
    assert_eq!(
        pt(&e, samurai),
        (4, 5),
        "Bushido +1/+1 lasts until end of turn"
    );

    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(
        pt(&e, samurai),
        (3, 4),
        "Bushido wore off; +1/+1 counter remains"
    );
}
