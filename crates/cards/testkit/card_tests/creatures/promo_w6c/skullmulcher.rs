//! `cards/sets/2008/src/ala/skullmulcher.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn skullmulcher() -> CardIndex {
    card_index("66cdbd34-a864-4c39-acac-9fb26ef4adf9")
}

#[test]
fn skullmulcher_devours_one_and_draws_per_devoured_creature() {
    let mut e = lk::game(
        SEED,
        &[llanowar_elves(), grizzly_bears()],
        &[],
        &[skullmulcher()],
        &[],
    );
    let elf = lk::obj(&e, lk::P0, llanowar_elves());
    let bear = lk::obj(&e, lk::P0, grizzly_bears());

    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 5)]);
    cast_with_floating(&mut e, lk::P0, skullmulcher());
    pass_until(&mut e, |e| {
        matches!(
            e.pending(),
            Pending::ChooseCards {
                prompt: ChoicePrompt::Devour { factor: 1 },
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

    let mulcher = lk::obj(&e, lk::P0, skullmulcher());
    assert_eq!(counters_on(&e, mulcher, CounterKind::P1P1), 2);
    assert_eq!(pt(&e, mulcher), (5, 5));
    assert_eq!(e.state().zones.list(ZoneLocation::Hand(lk::P0)).len(), 2);
}
