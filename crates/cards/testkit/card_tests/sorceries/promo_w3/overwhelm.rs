//! `cards/sorceries/promo_w3/overwhelm.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_core::generated::index;

// oracle_id = "caeaad5e-2d68-481c-9a35-c2c3b345963d"
fn overwhelm() -> CardIndex {
    card_index("caeaad5e-2d68-481c-9a35-c2c3b345963d")
}

/// `Overwhelm` (`{5}{G}{G}`, Convoke): convokes colored `{G}{G}` and generic
/// costs using untapped creatures, and pumps only your creatures `+3/+3` until
/// end of turn.
#[test]
fn overwhelm_convokes_and_pumps_only_your_creatures_until_end_of_turn() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                plains(),
                plains(),
                plains(),
                index::GRIZZLY_BEARS,
                index::LLANOWAR_ELVES,
                index::SAVANNAH_LIONS,
                index::HILL_GIANT,
            ],
        )
        .battlefield(1, &[index::GRIZZLY_BEARS])
        .hand(0, &[overwhelm()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let p0_plains = all_on_battlefield(&engine, p0, plains());
    let my_bears = on_battlefield(&engine, p0, index::GRIZZLY_BEARS).unwrap();
    let my_elf = on_battlefield(&engine, p0, index::LLANOWAR_ELVES).unwrap();
    let my_lions = on_battlefield(&engine, p0, index::SAVANNAH_LIONS).unwrap();
    let my_giant = on_battlefield(&engine, p0, index::HILL_GIANT).unwrap();
    let their_bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).unwrap();

    // Tap only the three Plains for {W}{W}{W} (leaving Llanowar Elves untapped
    // to convoke); convoke Bears + Elf ({G}{G}) and Lions + Giant ({2}).
    tap_mana_where(&mut engine, p0, |id| p0_plains.contains(&id));
    cast_with_floating(&mut engine, p0, overwhelm());
    let (convoke_options, _) =
        tap_to_pay_question(&engine).expect("Overwhelm prompts for convoke creatures");
    assert!(convoke_options.contains(&my_bears) && convoke_options.contains(&my_elf));
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![my_bears, my_elf, my_lions, my_giant],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(is_tapped(&engine, my_bears) && is_tapped(&engine, my_elf));
    assert_eq!(pt(&engine, my_bears), (5, 5));
    assert_eq!(pt(&engine, my_elf), (4, 4));
    assert_eq!(pt(&engine, my_lions), (5, 4));
    assert_eq!(pt(&engine, my_giant), (6, 6));
    assert_eq!(
        pt(&engine, their_bears),
        (2, 2),
        "opponent's creatures do not get +3/+3"
    );

    reach_their_main_phase(&mut engine, p1);
    assert_eq!(
        pt(&engine, my_bears),
        (2, 2),
        "+3/+3 wore off at end of turn"
    );
}
