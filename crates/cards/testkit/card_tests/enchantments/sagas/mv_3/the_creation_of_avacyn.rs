//! The Creation of Avacyn: one card, hidden, revealed and set free.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("7f32344f-06d8-4862-bfeb-f90a3e1d7fc2")
}

/// The three chapters with Serra Angel.
#[test]
fn a_creature_card_costs_its_mana_value_and_enters() {
    let angel = index::SERRA_ANGEL;
    let mut e = kit::game_now(SEED, &[], &[], &[card(), angel], &[]);
    let hidden = kit::put_on_top(&mut e, P0, angel);
    kit::float(
        &mut e,
        P0,
        &[(ManaColor::Black, 2), (ManaColor::Colorless, 1)],
    );
    cast_with_floating(&mut e, P0, card());
    let (_, options) = kit::card_choice(&mut e);
    assert!(options.contains(&hidden));
    kit::choose(&mut e, &[hidden]);
    kit::settle(&mut e);
    let face_down = |e: &Engine<RegistryLookup>| {
        let status = e.state().object(hidden).unwrap().status;
        status.contains(Status::FACE_DOWN)
    };
    assert_eq!(kit::zone_of(&e, hidden), Zone::Exile);
    assert!(face_down(&e));
    assert_eq!(kit::life(&e, P0), 20);

    // II — "Turn the exiled card face up. If it's a creature card, you lose
    // life equal to its mana value."
    pass_until(&mut e, |e| kit::life(e, P0) < 20);
    assert_eq!(kit::life(&e, P0), 15);
    assert!(!face_down(&e));

    // III — "You may put the exiled card onto the battlefield if it's a
    // creature card."
    let (_, options) = kit::card_choice(&mut e);
    assert_eq!(options, [hidden]);
    kit::choose(&mut e, &[hidden]);
    kit::settle(&mut e);
    assert_eq!(kit::obj(&e, P0, angel), hidden);
}

/// "If you don't put it onto the battlefield, put it into its owner's hand."
#[test]
fn another_card_goes_to_the_hand_and_costs_no_life() {
    let bolt = index::LIGHTNING_BOLT;
    let mut e = kit::game_now(SEED, &[], &[], &[card(), bolt], &[]);
    let hidden = kit::put_on_top(&mut e, P0, bolt);
    kit::float(
        &mut e,
        P0,
        &[(ManaColor::Black, 2), (ManaColor::Colorless, 1)],
    );
    cast_with_floating(&mut e, P0, card());
    kit::card_choice(&mut e);
    kit::choose(&mut e, &[hidden]);
    kit::settle(&mut e);
    pass_until(&mut e, |e| e.state().turn.active == P1);
    pass_until(&mut e, |e| kit::zone_of(e, hidden) == Zone::Hand);

    assert_eq!(kit::life(&e, P0), 20);
}
