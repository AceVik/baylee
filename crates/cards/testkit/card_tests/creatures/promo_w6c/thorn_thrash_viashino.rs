//! `cards/sets/2008/src/ala/thorn_thrash_viashino.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn thorn_thrash_viashino() -> CardIndex {
    card_index("83d9a5a2-09b0-44bf-b0b8-82a5fc53b00a")
}

#[test]
fn thorn_thrash_viashino_devours_two_and_gains_trample_for_green() {
    let mut e = lk::game(
        SEED,
        &[llanowar_elves()],
        &[llanowar_elves()],
        &[thorn_thrash_viashino()],
        &[],
    );
    let my_elf = lk::obj(&e, lk::P0, llanowar_elves());
    let their_elf = lk::obj(&e, lk::P1, llanowar_elves());

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 4)]);
    cast_with_floating(&mut e, lk::P0, thorn_thrash_viashino());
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
            objects: vec![my_elf],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    let viashino = lk::obj(&e, lk::P0, thorn_thrash_viashino());
    assert_eq!(pt(&e, viashino), (4, 4));

    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);
    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 1)]);
    activate(&mut e, lk::P0, thorn_thrash_viashino(), 0);
    lk::settle(&mut e);
    assert!(keywords(&e, viashino).contains(KeywordSet::TRAMPLE));

    let _ = lk::attack(&mut e, &[viashino]);
    lk::block(&mut e, &[(their_elf, viashino)]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 17, "3 trample damage over 1/1 Elf");

    reach_their_main_phase(&mut e, lk::P1);
    assert!(!keywords(&e, viashino).contains(KeywordSet::TRAMPLE));
}
