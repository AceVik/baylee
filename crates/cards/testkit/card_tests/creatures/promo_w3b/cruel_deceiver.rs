//! `crates/cards/sets/2004/src/chk/cruel_deceiver.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn cruel_deceiver() -> CardIndex {
    card_index("e0256da6-21f3-4019-9da0-75962b7f295c")
}

/// Cruel Deceiver ({1}{B} 2/1 Spirit):
/// "{1}: Look at the top card of your library."
/// "{2}: Reveal the top card of your library. If it's a land card, this
/// creature gains 'Whenever this creature deals damage to a creature, destroy
/// that creature' until end of turn. Activate only once each turn."
#[test]
fn cruel_deceiver_looks_reveals_land_for_destroy_trigger_and_respects_once_per_turn() {
    // Land on top (Forest backing library): look works, reveal grants destroy-on-damage
    // so 2/1 Cruel Deceiver destroys a blocking 4/5 Leatherback Baloth.
    let mut e = lk::game(
        SEED,
        &[cruel_deceiver()],
        &[index::LEATHERBACK_BALOTH],
        &[],
        &[],
    );
    let deceiver = lk::obj(&e, lk::P0, cruel_deceiver());
    let baloth = lk::obj(&e, lk::P1, index::LEATHERBACK_BALOTH);

    // Ability 0: look at the top card of your library.
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 5)]);
    activate(&mut e, lk::P0, cruel_deceiver(), 0);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        options,
        min,
        max,
        prompt,
        ..
    } = e.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!(prompt, ChoicePrompt::LookAtLibrary);
    assert_eq!((min, max), (0, 0));
    assert_eq!(options.len(), 1);
    e.apply(lk::P0, PlayerAction::ChooseObjects { objects: vec![] })
        .unwrap();
    lk::settle(&mut e);

    // Ability 1: reveal Forest -> grants destroy-on-damage trigger, once per turn.
    lk::use_ability(&mut e, lk::P0, cruel_deceiver(), 1, &[], &[]);
    assert!(
        !lk::offered(&e, cruel_deceiver(), lk::P0, 1),
        "ability 1 is limited to once each turn"
    );

    let _ = lk::attack(&mut e, &[deceiver]);
    lk::block(&mut e, &[(baloth, deceiver)]);
    lk::through_combat(&mut e);
    assert!(
        in_graveyard(&e, lk::P1, index::LEATHERBACK_BALOTH).is_some(),
        "damage from Cruel Deceiver triggered destroy on the 4/5 Baloth"
    );

    // Nonland on top: reveal grants no destroy trigger, so 4/5 Baloth survives with 2 damage.
    let mut e_miss = Duel::new(SEED, index::GRIZZLY_BEARS)
        .battlefield(0, &[cruel_deceiver()])
        .battlefield(1, &[index::LEATHERBACK_BALOTH])
        .start();
    keep_mulligans(&mut e_miss);
    reach_main_phase(&mut e_miss, lk::P0);
    let dec_m = lk::obj(&e_miss, lk::P0, cruel_deceiver());
    let bal_m = lk::obj(&e_miss, lk::P1, index::LEATHERBACK_BALOTH);

    lk::float(&mut e_miss, lk::P0, &[(ManaColor::Colorless, 2)]);
    lk::use_ability(&mut e_miss, lk::P0, cruel_deceiver(), 1, &[], &[]);
    let _ = lk::attack(&mut e_miss, &[dec_m]);
    lk::block(&mut e_miss, &[(bal_m, dec_m)]);
    lk::through_combat(&mut e_miss);

    assert!(
        on_battlefield(&e_miss, lk::P1, index::LEATHERBACK_BALOTH).is_some(),
        "revealing a nonland did not grant the destroy trigger"
    );
    assert_eq!(lk::damage_on(&e_miss, bal_m), 2);
}
