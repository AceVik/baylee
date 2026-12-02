//! `cards/creatures/promo_w3/forgotten_ancient.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn forgotten_ancient() -> CardIndex {
    card_index("2ef75cf3-30dc-4852-a6d1-1d6391fad022")
}

/// Forgotten Ancient ({3}{G} 0/3 Elemental):
/// "Whenever a player casts a spell, you may put a +1/+1 counter on this
/// creature."
/// "At the beginning of your upkeep, you may move any number of +1/+1 counters
/// from this creature onto other creatures."
#[test]
fn forgotten_ancient_grows_on_any_spell_and_moves_counters_in_upkeep() {
    let mut e = Duel::new(SEED, forest())
        .battlefield(0, &[forgotten_ancient(), grizzly_bears()])
        .hand(0, &[giant_growth(), giant_growth()])
        .hand(1, &[lightning_bolt()])
        .start();
    keep_mulligans(&mut e);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, false);
    reach_main_phase(&mut e, lk::P0);
    let ancient = lk::obj(&e, lk::P0, forgotten_ancient());
    let bear = lk::obj(&e, lk::P0, grizzly_bears());
    assert_eq!(pt(&e, ancient), (0, 3));

    // P0 casts a spell -> accept +1/+1 counter.
    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 1)]);
    cast_with_floating(&mut e, lk::P0, giant_growth());
    lk::aim(&mut e, &[bear], &[]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);
    assert_eq!(counters_on(&e, ancient, CounterKind::P1P1), 1);
    assert_eq!(pt(&e, ancient), (1, 4));

    // Opponent casts a spell -> accept +1/+1 counter.
    lk::pass_once(&mut e);
    lk::float(&mut e, lk::P1, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, lk::P1, lightning_bolt());
    lk::aim(&mut e, &[], &[lk::P0]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);
    assert_eq!(counters_on(&e, ancient, CounterKind::P1P1), 2);
    assert_eq!(pt(&e, ancient), (2, 5));

    // P0 casts another spell -> decline counter.
    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 1)]);
    cast_with_floating(&mut e, lk::P0, giant_growth());
    lk::aim(&mut e, &[bear], &[]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, false);
    lk::settle(&mut e);
    assert_eq!(counters_on(&e, ancient, CounterKind::P1P1), 2);

    // At the beginning of P0's next upkeep, move 1 of the 2 counters onto Grizzly Bears.
    pass_until(&mut e, |e| {
        e.state().turn.active == lk::P0
            && e.state().turn.step == Step::Upkeep
            && matches!(e.pending(), Pending::YesNo { .. })
    });
    lk::yes_no(&mut e, true);
    let Pending::ChooseNumber {
        player, min, max, ..
    } = e.pending().clone()
    else {
        panic!(
            "expected ChooseNumber for counter move, got {:?}",
            e.pending()
        );
    };
    assert_eq!((min, max), (0, 2));
    e.apply(player, PlayerAction::ChooseNumber(1)).unwrap();
    lk::settle(&mut e);

    assert_eq!(counters_on(&e, ancient, CounterKind::P1P1), 1);
    assert_eq!(pt(&e, ancient), (1, 4));
    assert_eq!(counters_on(&e, bear, CounterKind::P1P1), 1);
    assert_eq!(pt(&e, bear), (3, 3));
}
