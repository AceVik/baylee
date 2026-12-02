//! `cards/creatures/promo_w3/chartooth_cougar.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn chartooth_cougar() -> CardIndex {
    card_index("717152c3-2082-49aa-9274-a1a6abe54b65")
}

/// Chartooth Cougar ({5}{R} 4/4 Cat Beast):
/// "{R}: This creature gets +1/+0 until end of turn."
/// "Mountaincycling {2}"
#[test]
fn chartooth_cougar_mountaincycles_from_hand_for_2() {
    let mut e = Duel::new(SEED, mountain())
        .hand(0, &[chartooth_cougar()])
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, lk::P0);

    let cougar = in_hand(&e, lk::P0, chartooth_cougar()).expect("Cougar in hand");
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 2)]);
    activate(&mut e, lk::P0, chartooth_cougar(), 0);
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
        unreachable!()
    };
    assert_eq!(prompt, ChoicePrompt::SearchLibrary);
    let picked = options[0];
    e.apply(
        player,
        PlayerAction::ChooseObjects {
            objects: vec![picked],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert_eq!(lk::zone_of(&e, cougar), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, picked), Zone::Hand);
}

#[test]
fn chartooth_cougar_firebreathing_gives_plus_1_plus_0_until_eot() {
    let mut e = lk::game(SEED, &[chartooth_cougar()], &[], &[], &[]);
    let cougar = lk::obj(&e, lk::P0, chartooth_cougar());
    assert_eq!(pt(&e, cougar), (4, 4));

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 2)]);
    lk::use_ability(&mut e, lk::P0, chartooth_cougar(), 1, &[], &[]);
    lk::use_ability(&mut e, lk::P0, chartooth_cougar(), 1, &[], &[]);
    assert_eq!(pt(&e, cougar), (6, 4));

    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(pt(&e, cougar), (4, 4));
}
