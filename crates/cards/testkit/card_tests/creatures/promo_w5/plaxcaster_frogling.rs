//! `dis/plaxcaster_frogling.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn plaxcaster_frogling() -> CardIndex {
    card_index("8c1ea1a5-5966-4d14-8361-ffc6a8d1bd79")
}

/// Graft 3 enters with three +1/+1 counters, grafts onto an entering creature,
/// and `{2}` grants shroud until end of turn to a creature with a +1/+1 counter.
#[test]
fn plaxcaster_frogling_grafts_three_and_grants_shroud() {
    let mut e = lk::game(
        SEED,
        &[],
        &[scathe_zombies()],
        &[plaxcaster_frogling(), grizzly_bears()],
        &[lightning_bolt()],
    );
    let zombies = lk::obj(&e, lk::P1, scathe_zombies());

    lk::float(
        &mut e,
        lk::P0,
        &[
            (ManaColor::Colorless, 4),
            (ManaColor::Green, 2),
            (ManaColor::Blue, 1),
        ],
    );
    lk::cast_at(&mut e, lk::P0, plaxcaster_frogling(), &[], &[]);
    let frog = lk::obj(&e, lk::P0, plaxcaster_frogling());
    assert_eq!(counters_on(&e, frog, CounterKind::P1P1), 3);

    cast_with_floating(&mut e, lk::P0, grizzly_bears());
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);
    let bear = lk::obj(&e, lk::P0, grizzly_bears());
    assert_eq!(counters_on(&e, bear, CounterKind::P1P1), 1);

    activate(&mut e, lk::P0, plaxcaster_frogling(), 1);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("expected target choice");
    };
    assert!(options.contains(&bear));
    assert!(!options.contains(&zombies));
    lk::aim(&mut e, &[bear], &[]);
    lk::settle(&mut e);
    assert!(keywords(&e, bear).contains(KeywordSet::SHROUD));

    // Shroud prevents Lightning Bolt from targeting Bear.
    e.apply(lk::P0, PlayerAction::PassPriority).unwrap();
    lk::float(&mut e, lk::P1, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, lk::P1, lightning_bolt());
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("expected bolt targets");
    };
    assert!(!options.contains(&bear), "shroud stops targeting");
    lk::aim(&mut e, &[], &[lk::P0]);
    lk::settle(&mut e);
}
