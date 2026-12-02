//! `cards/creatures/promo_w6f/cemetery_puca.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn cemetery_puca() -> CardIndex {
    card_index("7e93ea61-bc16-4d22-a5e5-e6ba0f7ae14f")
}

/// Cemetery Puca ({1}{U/B}{U/B} 1/2 Shapeshifter):
/// "Whenever a creature dies, you may pay {1}. If you do, this creature becomes
/// a copy of that creature, except it has this ability."
#[test]
fn cemetery_puca_pays_one_to_copy_dying_creatures_and_retains_its_trigger() {
    let mut e = lk::game(
        SEED,
        &[cemetery_puca(), grizzly_bears(), serra_angel()],
        &[],
        &[lightning_bolt(), vindicate()],
        &[],
    );
    let puca = lk::obj(&e, lk::P0, cemetery_puca());
    let bear = lk::obj(&e, lk::P0, grizzly_bears());
    let angel = lk::obj(&e, lk::P0, serra_angel());
    assert_eq!(pt(&e, puca), (1, 2));

    // Kill Grizzly Bears (2/2): pay {1} to copy it.
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, lk::P0, lightning_bolt());
    lk::aim(&mut e, &[bear], &[]);
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 1)]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);

    assert_eq!(lk::pool_total(&e, lk::P0), 0);
    assert_eq!(pt(&e, puca), (2, 2));
    assert!(!keywords(&e, puca).contains(KeywordSet::FLYING));

    // Kill Serra Angel (4/4 Flying Vigilance): retained ability triggers again!
    lk::float(
        &mut e,
        lk::P0,
        &[
            (ManaColor::Colorless, 1),
            (ManaColor::White, 1),
            (ManaColor::Black, 1),
        ],
    );
    cast_with_floating(&mut e, lk::P0, vindicate());
    lk::aim(&mut e, &[angel], &[]);
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 1)]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);

    assert_eq!(lk::pool_total(&e, lk::P0), 0);
    assert_eq!(pt(&e, puca), (4, 4));
    assert!(keywords(&e, puca).contains(KeywordSet::FLYING));
    assert!(keywords(&e, puca).contains(KeywordSet::VIGILANCE));

    // Declining to pay {1} leaves Cemetery Puca unchanged and keeps the mana.
    let mut e2 = lk::game(
        SEED,
        &[cemetery_puca(), grizzly_bears()],
        &[],
        &[lightning_bolt()],
        &[],
    );
    let puca2 = lk::obj(&e2, lk::P0, cemetery_puca());
    let bear2 = lk::obj(&e2, lk::P0, grizzly_bears());
    lk::float(&mut e2, lk::P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e2, lk::P0, lightning_bolt());
    lk::aim(&mut e2, &[bear2], &[]);
    lk::float(&mut e2, lk::P0, &[(ManaColor::Colorless, 1)]);
    pass_until(&mut e2, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e2, false);
    lk::settle(&mut e2);

    assert_eq!(lk::pool_total(&e2, lk::P0), 1);
    assert_eq!(pt(&e2, puca2), (1, 2));
}
