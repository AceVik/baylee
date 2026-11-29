//! `cards/enchantments/mv_2/underworld_breach.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

/// Underworld Breach: the sentence it keeps is the one that takes it away.
///
/// Escape is refused by name — no `Modifier` grants a casting permission out
/// of a graveyard with its own cost — so what is left is "at the beginning of
/// the end step, sacrifice this enchantment", and a card that did nothing at
/// all would sit on the battlefield forever.
#[test]
fn underworld_breach_sacrifices_itself_at_the_end_step() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(407, forest())
        .battlefield(0, &[underworld_breach()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);
    assert!(
        on_battlefield(&engine, p0, underworld_breach()).is_some(),
        "it is on the battlefield during the main phase"
    );

    pass_until(&mut engine, |e| {
        matches!(e.state().turn.phase, Phase::Ending)
    });
    pass_until(&mut engine, stack_is_empty);
    assert!(
        on_battlefield(&engine, p0, underworld_breach()).is_none(),
        "and it sacrifices itself at the beginning of the end step"
    );
    assert!(
        in_graveyard(&engine, p0, underworld_breach()).is_some(),
        "a sacrifice puts it in its owner's graveyard"
    );
}

#[test]
fn underworld_breach_offers_colored_graveyard_spell_in_payable_and_escapes_it() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut e = Duel::new(SEED, forest())
        .battlefield(0, &[underworld_breach(), mountain()])
        .hand(
            0,
            &[
                baylee_core::generated::index::LIGHTNING_BOLT,
                forest(),
                forest(),
                forest(),
            ],
        )
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, p0);

    let bolt = hand_to_graveyard(&mut e, p0, baylee_core::generated::index::LIGHTNING_BOLT);
    let f1 = hand_to_graveyard(&mut e, p0, forest());
    let f2 = hand_to_graveyard(&mut e, p0, forest());

    // With only 2 other cards in the graveyard, Escape (exile 3) is neither castable nor payable.
    let Pending::Priority { legal, .. } = e.pending().clone() else {
        panic!("expected priority");
    };
    assert!(
        !legal.castable.contains(&bolt) && !legal.payable.contains(&bolt),
        "Escape requires 3 other graveyard cards before appearing in legal.payable"
    );

    // Adding the 3rd fodder card makes Lightning Bolt payable via the untapped Mountain.
    let f3 = hand_to_graveyard(&mut e, p0, forest());
    let Pending::Priority { legal, .. } = e.pending().clone() else {
        panic!("expected priority");
    };
    assert!(
        !legal.castable.contains(&bolt),
        "empty mana pool cannot cast Lightning Bolt without tapping mana"
    );
    assert!(
        legal.payable.contains(&bolt),
        "Underworld Breach must expose nonzero-cost graveyard spells in legal.payable"
    );

    // Tap the Mountain, cast Lightning Bolt via Escape, exile the 3 fodder cards, and resolve.
    tap_all_mana_but(&mut e, p0, None);
    let Pending::Priority { legal, .. } = e.pending().clone() else {
        panic!("expected priority after tapping Mountain");
    };
    assert!(
        legal.castable.contains(&bolt),
        "floating {{R}} moves Lightning Bolt into legal.castable"
    );

    e.apply(p0, PlayerAction::CastSpell { card: bolt })
        .expect("begin casting Lightning Bolt from graveyard via Escape");
    for _ in 0..16 {
        match e.pending().clone() {
            Pending::ChooseTargets { .. } => {
                e.apply(
                    p0,
                    PlayerAction::ChooseTargets {
                        objects: vec![],
                        players: vec![p1],
                    },
                )
                .expect("target opponent with escaped Lightning Bolt");
            }
            Pending::ChooseCards { options, min, .. } => {
                assert_eq!(min, 3, "Underworld Breach escape exiles 3 other cards");
                let exile: Vec<ObjectId> = [f1, f2, f3]
                    .into_iter()
                    .filter(|id| options.contains(id))
                    .collect();
                assert_eq!(
                    exile.len(),
                    3,
                    "all 3 fodder cards are legal escape exile choices"
                );
                e.apply(p0, PlayerAction::ChooseObjects { objects: exile })
                    .expect("exile 3 cards for Escape");
            }
            Pending::Priority { .. } => break,
            other => panic!("unexpected pending during Escape cast: {other:?}"),
        }
    }
    pass_until(&mut e, stack_is_empty);

    assert_eq!(
        e.state().players[usize::from(p1.get())].life,
        17,
        "escaped Lightning Bolt dealt 3 damage to opponent"
    );
    let exile = e.state().zones.list(ZoneLocation::Exile(p0));
    assert!(
        exile.contains(&f1) && exile.contains(&f2) && exile.contains(&f3),
        "all 3 fodder cards were exiled as part of the Escape cost"
    );
    assert!(
        e.state()
            .zones
            .list(ZoneLocation::Graveyard(p0))
            .contains(&bolt),
        "escaped Lightning Bolt returned to its owner's graveyard after resolving"
    );
}
