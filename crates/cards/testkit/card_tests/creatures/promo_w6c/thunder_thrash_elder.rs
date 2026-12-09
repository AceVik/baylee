//! `cards/sets/2008/src/ala/thunder_thrash_elder.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn thunder_thrash_elder() -> CardIndex {
    card_index("aef6c5b3-824f-4b7d-9671-1ed61d547717")
}

#[test]
fn thunder_thrash_elder_devours_three_counters_per_sacrificed_creature() {
    let mut e = lk::game(
        SEED,
        &[llanowar_elves(), grizzly_bears()],
        &[],
        &[thunder_thrash_elder()],
        &[],
    );
    let elf = lk::obj(&e, lk::P0, llanowar_elves());
    let bear = lk::obj(&e, lk::P0, grizzly_bears());

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 3)]);
    cast_with_floating(&mut e, lk::P0, thunder_thrash_elder());
    pass_until(&mut e, |e| {
        matches!(
            e.pending(),
            Pending::ChooseCards {
                prompt: ChoicePrompt::Devour { factor: 3 },
                ..
            }
        )
    });
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![elf, bear],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    let elder = lk::obj(&e, lk::P0, thunder_thrash_elder());
    assert_eq!(counters_on(&e, elder, CounterKind::P1P1), 6);
    assert_eq!(pt(&e, elder), (7, 7));

    // Declining devour leaves a 1/1 body.
    let mut e2 = lk::game(
        SEED,
        &[llanowar_elves()],
        &[],
        &[thunder_thrash_elder()],
        &[],
    );
    lk::float(&mut e2, lk::P0, &[(ManaColor::Red, 3)]);
    cast_with_floating(&mut e2, lk::P0, thunder_thrash_elder());
    pass_until(&mut e2, |e| {
        matches!(
            e.pending(),
            Pending::ChooseCards {
                prompt: ChoicePrompt::Devour { factor: 3 },
                ..
            }
        )
    });
    e2.apply(lk::P0, PlayerAction::ChooseObjects { objects: vec![] })
        .unwrap();
    lk::settle(&mut e2);
    let elder2 = lk::obj(&e2, lk::P0, thunder_thrash_elder());
    assert_eq!(pt(&e2, elder2), (1, 1));
    assert!(on_battlefield(&e2, lk::P0, llanowar_elves()).is_some());
}
