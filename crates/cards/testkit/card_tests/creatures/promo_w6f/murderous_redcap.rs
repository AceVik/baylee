//! `cards/creatures/promo_w6f/murderous_redcap.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn murderous_redcap() -> CardIndex {
    card_index("a498bc70-36e7-4454-bc44-906893df38b8")
}

/// Murderous Redcap ({2}{B/R}{B/R} 2/2 Goblin Assassin):
/// "When this creature enters, it deals damage equal to its power to any target."
/// "Persist"
#[test]
fn murderous_redcap_deals_two_entering_persists_as_1_1_and_deals_one_on_return() {
    let mut e = lk::game(
        SEED,
        &[],
        &[],
        &[murderous_redcap(), lightning_bolt(), lightning_bolt()],
        &[],
    );

    // Cast with hybrid {2}{B}{R}: ETB deals 2 damage to opponent.
    lk::float(
        &mut e,
        lk::P0,
        &[
            (ManaColor::Colorless, 2),
            (ManaColor::Black, 1),
            (ManaColor::Red, 1),
        ],
    );
    cast_with_floating(&mut e, lk::P0, murderous_redcap());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[], &[lk::P1]);
    lk::settle(&mut e);

    let redcap = lk::obj(&e, lk::P0, murderous_redcap());
    assert_eq!(pt(&e, redcap), (2, 2));
    assert!(keywords(&e, redcap).contains(KeywordSet::PERSIST));
    assert_eq!(lk::life(&e, lk::P1), 18);

    // Kill it with Lightning Bolt: persists as 1/1 with a -1/-1 counter, ETB deals 1.
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, lk::P0, lightning_bolt());
    lk::aim(&mut e, &[redcap], &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[], &[lk::P1]);
    lk::settle(&mut e);

    let back = lk::obj(&e, lk::P0, murderous_redcap());
    assert_eq!(counters_on(&e, back, CounterKind::M1M1), 1);
    assert_eq!(pt(&e, back), (1, 1));
    assert_eq!(lk::life(&e, lk::P1), 17);

    // Second death: already had a -1/-1 counter, so it stays in the graveyard.
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P0, lightning_bolt(), &[back], &[]);
    assert!(on_battlefield(&e, lk::P0, murderous_redcap()).is_none());
    assert!(in_graveyard(&e, lk::P0, murderous_redcap()).is_some());
}
