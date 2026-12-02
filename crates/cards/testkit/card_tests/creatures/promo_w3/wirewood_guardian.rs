//! `cards/creatures/promo_w3/wirewood_guardian.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn wirewood_guardian() -> CardIndex {
    card_index("61ade140-5b11-4882-82e5-a075fc80b260")
}

/// Wirewood Guardian ({5}{G}{G} 6/6 Elf Mutant):
/// "Forestcycling {2}"
#[test]
fn wirewood_guardian_forestcycles_for_a_forest_and_is_a_6_6() {
    let mut e = Duel::new(SEED, forest())
        .battlefield(0, &[wirewood_guardian()])
        .hand(0, &[wirewood_guardian()])
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, lk::P0);

    let guardian = lk::obj(&e, lk::P0, wirewood_guardian());
    assert_eq!(pt(&e, guardian), (6, 6));

    let lib_before = library_size(&e, lk::P0);
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 2)]);
    activate(&mut e, lk::P0, wirewood_guardian(), 0);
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
    assert!(in_graveyard(&e, lk::P0, wirewood_guardian()).is_some());
    assert_eq!(lk::zone_of(&e, found), Zone::Hand);
    assert_eq!(library_size(&e, lk::P0), lib_before - 1);
}
