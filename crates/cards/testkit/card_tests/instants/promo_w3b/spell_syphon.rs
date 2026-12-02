//! `Spell Syphon` — `{1}{U}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn spell_syphon() -> CardIndex {
    card_index("f30e9371-2c12-496a-80e1-40c3408defed")
}

/// Oracle: "Counter target spell unless its controller pays {1} for each blue
/// permanent you control."
#[test]
fn spell_syphon_lets_controller_pay_exact_blue_count_and_counters_when_unpaid() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .hand(0, &[spell_syphon()])
        .hand(1, &[index::GRIZZLY_BEARS])
        .battlefield(
            0,
            &[island(), island(), index::HORNED_TURTLE, index::AZURE_DRAKE],
        )
        .battlefield(1, &[forest(), forest(), forest(), forest()])
        .start();
    keep_mulligans(&mut engine);
    reach_their_main_phase(&mut engine, p1);

    // P0 controls 2 blue permanents (Islands are colorless).
    // P1 casts Grizzly Bears ({1}{G}) off 4 Forests, leaving 2 mana floating.
    cast_from_hand(&mut engine, p1, index::GRIZZLY_BEARS);
    let bears_spell = on_stack(&engine, index::GRIZZLY_BEARS).unwrap();
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == p0),
    );

    cast_from_hand(&mut engine, p0, spell_syphon());
    aim_at(&mut engine, p0, bears_spell);

    let mut saw_tax = None;
    partials_w1b_kit::drive(&mut engine, stack_is_empty, |_, pending| match pending {
        Pending::YesNo {
            player,
            prompt: YesNoPrompt::PayTax { mana },
            ..
        } => {
            assert_eq!(*player, p1);
            saw_tax = Some(*mana);
            Some(PlayerAction::YesNo(true))
        }
        _ => None,
    });
    assert_eq!(saw_tax, Some(2));
    assert!(
        on_battlefield(&engine, p1, index::GRIZZLY_BEARS).is_some(),
        "paying {{2}} saves Grizzly Bears"
    );

    // Game 2: P1 taps out to cast Grizzly Bears and cannot/declines to pay {2} -> countered.
    let mut engine2 = Duel::new(SEED, island())
        .hand(0, &[spell_syphon()])
        .hand(1, &[index::GRIZZLY_BEARS])
        .battlefield(
            0,
            &[island(), island(), index::HORNED_TURTLE, index::AZURE_DRAKE],
        )
        .battlefield(1, &[forest(), forest()])
        .start();
    keep_mulligans(&mut engine2);
    reach_their_main_phase(&mut engine2, p1);

    cast_from_hand(&mut engine2, p1, index::GRIZZLY_BEARS);
    let bears2 = on_stack(&engine2, index::GRIZZLY_BEARS).unwrap();
    pass_until(
        &mut engine2,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == p0),
    );
    cast_from_hand(&mut engine2, p0, spell_syphon());
    aim_at(&mut engine2, p0, bears2);

    let mut saw_tax2 = None;
    partials_w1b_kit::drive(&mut engine2, stack_is_empty, |_, pending| match pending {
        Pending::YesNo {
            player,
            prompt: YesNoPrompt::PayTax { mana },
            ..
        } => {
            assert_eq!(*player, p1);
            saw_tax2 = Some(*mana);
            Some(PlayerAction::YesNo(false))
        }
        _ => None,
    });
    assert_eq!(saw_tax2, Some(2));
    assert_eq!(partials_w1b_kit::zone_of(&engine2, bears2), Zone::Graveyard);
    assert!(on_battlefield(&engine2, p1, index::GRIZZLY_BEARS).is_none());
}
