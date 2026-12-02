//! `cards/2004/src/dst/psychic_overload.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn psychic_overload() -> CardIndex {
    card_index("c50354fc-7dfe-4ea7-87dd-488ca6213344")
}

/// `Psychic Overload` ({3}{U}, Enchantment — Aura):
/// ETB taps enchanted permanent, keeps it tapped across its controller's untap
/// step, and grants discarding two artifact cards to untap it.
#[test]
fn psychic_overload_taps_locks_untap_and_untaps_on_two_discarded_artifacts() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, island())
        .battlefield(
            0,
            &[island(), island(), island(), island(), grizzly_bears()],
        )
        .hand(0, &[psychic_overload(), sol_ring(), sol_ring(), plains()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    assert!(!is_tapped(&engine, bears));

    cast_from_hand(&mut engine, p0, psychic_overload());
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![bears],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(is_tapped(&engine, bears));

    // Next Turn 2 untap leaves Bears tapped!
    reach_their_main_phase(&mut engine, p0);
    assert!(is_tapped(&engine, bears));

    // Bears now has granted ability: Discard two artifact cards -> Untap this permanent.
    let Pending::Priority { legal, .. } = engine.pending().clone() else {
        unreachable!()
    };
    let &(_, ability_index) = legal
        .abilities
        .iter()
        .find(|&&(src, _)| src == bears)
        .expect("Psychic Overload grants untap ability to enchanted permanent");
    engine
        .apply(
            p0,
            PlayerAction::ActivateAbility {
                source: bears,
                ability_index,
            },
        )
        .unwrap();
    while let Pending::ChooseCards {
        player,
        options,
        prompt: ChoicePrompt::CostDiscard,
        ..
    } = engine.pending().clone()
    {
        assert_eq!(player, p0);
        assert!(options.iter().all(|&id| {
            engine
                .state()
                .object(id)
                .unwrap()
                .characteristics()
                .types
                .contains(TypeSet::ARTIFACT)
        }));
        engine
            .apply(
                p0,
                PlayerAction::ChooseObjects {
                    objects: vec![options[0]],
                },
            )
            .unwrap();
    }
    pass_until(&mut engine, stack_is_empty);
    assert!(!is_tapped(&engine, bears));
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Graveyard(p0)).len(),
        2
    );
}
