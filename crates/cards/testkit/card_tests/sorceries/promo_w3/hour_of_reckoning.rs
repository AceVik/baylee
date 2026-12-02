//! `cards/sorceries/promo_w3/hour_of_reckoning.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_core::generated::index;

// oracle_id = "3bc13640-03f8-4b19-b0a4-7e7cb5271c0c"
fn hour_of_reckoning() -> CardIndex {
    card_index("3bc13640-03f8-4b19-b0a4-7e7cb5271c0c")
}

/// `Hour of Reckoning` (`{4}{W}{W}{W}`, Convoke): taps creatures (paying colored
/// and generic mana) to help cast it, then destroys all nontoken creatures while
/// sparing creature tokens.
#[test]
fn hour_of_reckoning_convokes_and_destroys_only_nontoken_creatures() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[
                plains(),
                plains(),
                plains(),
                forest(),
                forest(),
                index::SAVANNAH_LIONS,
                index::GRIZZLY_BEARS,
            ],
        )
        .battlefield(1, &[index::HILL_GIANT, index::LLANOWAR_ELVES])
        .hand(0, &[index::RAISE_THE_ALARM, hour_of_reckoning()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let p0_plains = all_on_battlefield(&engine, p0, plains());
    let lions = on_battlefield(&engine, p0, index::SAVANNAH_LIONS).unwrap();
    let bears = on_battlefield(&engine, p0, index::GRIZZLY_BEARS).unwrap();

    // Create two 1/1 white Soldier tokens with Raise the Alarm ({1}{W}).
    tap_mana_where(&mut engine, p0, |id| p0_plains[..2].contains(&id));
    cast_with_floating(&mut engine, p0, index::RAISE_THE_ALARM);
    pass_until(&mut engine, stack_is_empty);

    let tokens = tokens_of(&engine, p0);
    assert_eq!(tokens.len(), 2, "two Soldier tokens created");

    // Float {W}{G}{G} from remaining 1 Plains + 2 Forests; convoke 4 creatures
    // (2 white tokens pay {W}{W}, Lions + Bears pay {2}) for {4}{W}{W}{W}.
    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, hour_of_reckoning());
    let (convoke_options, _) =
        tap_to_pay_question(&engine).expect("Hour of Reckoning asks for convoke taps");
    assert!(convoke_options.contains(&tokens[0]) && convoke_options.contains(&tokens[1]));
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![tokens[0], tokens[1], lions, bears],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p0, index::SAVANNAH_LIONS).is_some());
    assert!(in_graveyard(&engine, p0, index::GRIZZLY_BEARS).is_some());
    assert!(in_graveyard(&engine, p1, index::HILL_GIANT).is_some());
    assert!(in_graveyard(&engine, p1, index::LLANOWAR_ELVES).is_some());
    assert_eq!(
        tokens_of(&engine, p0).len(),
        2,
        "both creature tokens survive Hour of Reckoning"
    );
    assert!(
        is_tapped(&engine, tokens[0]) && is_tapped(&engine, tokens[1]),
        "convoking tapped the surviving tokens"
    );
}
