//! `cards/sets/2008/src/ala/tar_fiend.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn tar_fiend() -> CardIndex {
    card_index("82bc2ee1-9b51-4b3b-804b-1b4e8aab9a4f")
}

#[test]
fn tar_fiend_devours_two_and_makes_target_player_discard_per_devour() {
    let mut e = lk::game(
        SEED,
        &[llanowar_elves(), grizzly_bears()],
        &[],
        &[tar_fiend()],
        &[plains(), island(), mountain()],
    );
    let elf = lk::obj(&e, lk::P0, llanowar_elves());
    let bear = lk::obj(&e, lk::P0, grizzly_bears());

    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 6)]);
    cast_with_floating(&mut e, lk::P0, tar_fiend());
    pass_until(&mut e, |e| {
        matches!(
            e.pending(),
            Pending::ChooseCards {
                prompt: ChoicePrompt::Devour { factor: 2 },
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
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[], &[lk::P1]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::ChooseCards { .. }));
    let Pending::ChooseCards { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    e.apply(
        lk::P1,
        PlayerAction::ChooseObjects {
            objects: options.into_iter().take(2).collect(),
        },
    )
    .unwrap();
    lk::settle(&mut e);

    let fiend = lk::obj(&e, lk::P0, tar_fiend());
    assert_eq!(counters_on(&e, fiend, CounterKind::P1P1), 4);
    assert_eq!(pt(&e, fiend), (8, 8));
    assert_eq!(e.state().zones.list(ZoneLocation::Hand(lk::P1)).len(), 1);
    assert_eq!(e.state().zones.list(ZoneLocation::Graveyard(lk::P1)).len(), 2);
}
