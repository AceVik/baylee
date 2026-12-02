//! `cards/creatures/promo_w3/twisted_abomination.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn twisted_abomination() -> CardIndex {
    card_index("139af10d-a3e5-4ade-b876-87324e6c8017")
}

/// Twisted Abomination ({5}{B} 5/3 Zombie Mutant):
/// "{B}: Regenerate this creature."
/// "Swampcycling {2}"
#[test]
fn twisted_abomination_swampcycles_for_a_swamp_from_library() {
    let mut e = Duel::new(SEED, swamp())
        .hand(0, &[twisted_abomination()])
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, lk::P0);

    let lib_before = library_size(&e, lk::P0);
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 2)]);
    activate(&mut e, lk::P0, twisted_abomination(), 0);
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

    assert_eq!(lk::pool_total(&e, lk::P0), 0);
    assert!(in_graveyard(&e, lk::P0, twisted_abomination()).is_some());
    assert_eq!(lk::zone_of(&e, found), Zone::Hand);
    assert_eq!(library_size(&e, lk::P0), lib_before - 1);
}

#[test]
fn twisted_abomination_regenerates_for_black_mana() {
    let mut e = lk::game(SEED, &[twisted_abomination()], &[], &[vindicate()], &[]);
    let abom = lk::obj(&e, lk::P0, twisted_abomination());
    assert_eq!(pt(&e, abom), (5, 3));

    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 1)]);
    lk::use_ability(&mut e, lk::P0, twisted_abomination(), 1, &[], &[]);
    assert_eq!(lk::pool_total(&e, lk::P0), 0);

    lk::float(
        &mut e,
        lk::P0,
        &[
            (ManaColor::Colorless, 1),
            (ManaColor::White, 1),
            (ManaColor::Black, 1),
        ],
    );
    lk::cast_at(&mut e, lk::P0, vindicate(), &[abom], &[]);

    assert_eq!(lk::zone_of(&e, abom), Zone::Battlefield);
    assert!(
        lk::tapped(&e, abom),
        "regeneration shield saved it and tapped it"
    );
}
