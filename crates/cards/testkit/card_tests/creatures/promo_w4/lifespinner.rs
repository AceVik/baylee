//! `cards/creatures/promo_w4/lifespinner.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn lifespinner() -> CardIndex {
    card_index("0fb26acd-891d-471d-98d8-73c6f940052b")
}

/// Lifespinner ({3}{G} 3/3 Spirit):
/// "{T}, Sacrifice three Spirits: Search your library for a legendary Spirit
/// permanent card, put it onto the battlefield, then shuffle."
#[test]
fn lifespinner_sacrifices_three_spirits_to_tutor_legendary_spirit_to_battlefield() {
    // Only two Spirits controlled: cannot activate.
    let mut e_two = lk::game(
        SEED,
        &[lifespinner(), index::MURMURING_PHANTASM],
        &[],
        &[],
        &[],
    );
    assert!(!lk::offered(&e_two, lifespinner(), lk::P0, 0));

    // Three Spirits controlled, library holds legendary Spirit Yargle, Glutton of Urborg.
    let mut e = Duel::new(SEED, index::YARGLE_GLUTTON_OF_URBORG)
        .battlefield(
            0,
            &[
                lifespinner(),
                index::MURMURING_PHANTASM,
                index::GEIST_OF_THE_MOORS,
            ],
        )
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, lk::P0);

    let spinner = lk::obj(&e, lk::P0, lifespinner());
    let phantasm = lk::obj(&e, lk::P0, index::MURMURING_PHANTASM);
    let geist = lk::obj(&e, lk::P0, index::GEIST_OF_THE_MOORS);
    assert_eq!(pt(&e, spinner), (3, 3));

    assert!(lk::offered(&e, lifespinner(), lk::P0, 0));
    activate(&mut e, lk::P0, lifespinner(), 0);
    for sac in [spinner, phantasm, geist] {
        let Pending::ChooseCards { player, .. } = e.pending().clone() else {
            panic!("expected Spirit sacrifice prompt, got {:?}", e.pending());
        };
        e.apply(player, PlayerAction::ChooseObjects { objects: vec![sac] })
            .unwrap();
    }

    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player,
        options,
        prompt,
        ..
    } = e.pending().clone()
    else {
        unreachable!();
    };
    assert_eq!(prompt, ChoicePrompt::SearchLibrary);
    let found = options[0];
    e.apply(
        player,
        PlayerAction::ChooseObjects {
            objects: vec![found],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert_eq!(lk::zone_of(&e, spinner), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, phantasm), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, geist), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, found), Zone::Battlefield);
    assert_eq!(pt(&e, found), (9, 3));
}
