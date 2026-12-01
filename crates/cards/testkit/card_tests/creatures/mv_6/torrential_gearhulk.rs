//! `cards/sets/2016/src/kld/torrential_gearhulk.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

/// Regression test for report `01a22e4d`: when Torrential Gearhulk's ETB
/// casts Cryptic Command from the graveyard without paying its mana cost while
/// untapped mana sources (e.g. an Island or Sol Ring) remain on the
/// battlefield, no `{0}` `PaymentWindow` opens — the free cast proceeds
/// directly to the stack after choosing modes and targets.
#[test]
fn torrential_gearhulk_free_casts_cryptic_command_without_opening_payment_window() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let gearhulk = baylee_core::generated::index::TORRENTIAL_GEARHULK;
    let mut engine = Duel::new(SEED, island())
        .battlefield(
            0,
            &[
                island(),
                island(),
                island(),
                island(),
                island(),
                island(),
                island(),
                island(),
                island(),
                island(),
                sol_ring(),
            ],
        )
        .battlefield(1, &[llanowar_elves()])
        .hand(0, &[cryptic_command(), gearhulk])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // First cast Cryptic Command normally (modes: bounce permanent + draw) so it sits in graveyard.
    let elves = on_battlefield(&engine, p1, llanowar_elves()).unwrap();
    let islands = all_on_battlefield(&engine, p0, island());
    for &land in &islands[..4] {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: land })
            .unwrap();
    }
    let cryptic = in_hand(&engine, p0, cryptic_command()).unwrap();
    engine
        .apply(p0, PlayerAction::CastSpell { card: cryptic })
        .unwrap();
    let _ = choose_modes(&mut engine, p0, 0b1010);
    let _ = aim_at(&mut engine, p0, elves);
    pass_until(&mut engine, stack_is_empty);
    assert!(in_graveyard(&engine, p0, cryptic_command()).is_some());
    assert!(in_hand(&engine, p1, llanowar_elves()).is_some());

    // Now cast Torrential Gearhulk with 5 Islands + Sol Ring, leaving one Island untouched/untapped.
    let kept_untapped = islands[9];
    for &land in &islands[4..9] {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: land })
            .unwrap();
    }
    let ring = on_battlefield(&engine, p0, sol_ring()).unwrap();
    engine
        .apply(
            p0,
            PlayerAction::ActivateAbility {
                source: ring,
                ability_index: 0,
            },
        )
        .unwrap();
    let hulk = in_hand(&engine, p0, gearhulk).unwrap();
    engine
        .apply(p0, PlayerAction::CastSpell { card: hulk })
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let gy_cryptic = in_graveyard(&engine, p0, cryptic_command()).unwrap();
    let _ = aim_at(&mut engine, p0, gy_cryptic);

    // Gearhulk ETB resolves -> asks ChooseCards to cast the targeted instant.
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![gy_cryptic],
            },
        )
        .unwrap();

    // Choose modes 1 + 4 (tap all creatures opponents control + draw a card — zero targets).
    let _ = choose_modes(&mut engine, p0, 0b1100);

    // Bug before fix: `cast_or_make_miracle_mana` opened a `{0}` PaymentWindow
    // because `kept_untapped` (an untapped Island) made `legal.has_mana_source()` true!
    // After fix: Cryptic Command is cast directly onto the stack and pending is Priority.
    assert!(
        matches!(engine.pending(), Pending::Priority { .. }),
        "free cast via Torrential Gearhulk must not open a PaymentWindow, got {:?}",
        engine.pending()
    );
    assert!(
        !is_tapped(&engine, kept_untapped),
        "remaining Island was never needed or tapped"
    );
    assert!(
        on_stack(&engine, cryptic_command()).is_some(),
        "Cryptic Command is on the stack"
    );

    let library_before = library_size(&engine, p0);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(library_size(&engine, p0), library_before - 1);
    assert_eq!(
        engine.state().object(gy_cryptic).map(|o| o.zone),
        Some(Zone::Exile),
        "Torrential Gearhulk exiles the resolved instant instead of putting it in graveyard"
    );
}
