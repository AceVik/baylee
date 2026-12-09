//! `cards/sets/2008/src/ala/kresh_the_bloodbraided.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn kresh_the_bloodbraided() -> CardIndex {
    card_index("6343cf6f-b1e3-49ce-8933-8fe6c9dc83f3")
}

#[test]
fn kresh_gains_counters_equal_to_dying_creatures_power_when_accepted() {
    let mut e = lk::game(
        SEED,
        &[kresh_the_bloodbraided(), grizzly_bears()],
        &[serra_angel(), llanowar_elves()],
        &[lightning_bolt(), vindicate(), lightning_bolt()],
        &[],
    );
    let kresh = lk::obj(&e, lk::P0, kresh_the_bloodbraided());
    let bear = lk::obj(&e, lk::P0, grizzly_bears());
    let angel = lk::obj(&e, lk::P1, serra_angel());
    let elf = lk::obj(&e, lk::P1, llanowar_elves());
    assert_eq!(pt(&e, kresh), (3, 3));

    lk::float(
        &mut e,
        lk::P0,
        &[
            (ManaColor::Red, 2),
            (ManaColor::White, 2),
            (ManaColor::Black, 1),
        ],
    );
    // Kill P0's 2/2 Bear and accept -> +2/+2 counters (5/5).
    lk::cast_at(&mut e, lk::P0, lightning_bolt(), &[bear], &[]);
    assert_eq!(counters_on(&e, kresh, CounterKind::P1P1), 2);
    assert_eq!(pt(&e, kresh), (5, 5));

    // Kill P1's 1/1 Elf but decline the optional trigger -> counters stay 2.
    cast_with_floating(&mut e, lk::P0, lightning_bolt());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[elf], &[]);
    pass_until(&mut e, |e| {
        matches!(
            e.pending(),
            Pending::YesNo {
                prompt: YesNoPrompt::MayDo,
                ..
            }
        )
    });
    lk::yes_no(&mut e, false);
    lk::settle(&mut e);
    assert_eq!(counters_on(&e, kresh, CounterKind::P1P1), 2);

    // Destroy P1's 4/4 Serra Angel and accept -> +4 counters (6 total, 9/9).
    lk::cast_at(&mut e, lk::P0, vindicate(), &[angel], &[]);
    assert_eq!(counters_on(&e, kresh, CounterKind::P1P1), 6);
    assert_eq!(pt(&e, kresh), (9, 9));
}
