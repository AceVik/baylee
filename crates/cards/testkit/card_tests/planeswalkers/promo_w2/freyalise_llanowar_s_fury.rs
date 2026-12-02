//! `cards/sets/2014/src/c14/freyalise_llanowar_s_fury.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn freyalise_llanowar_s_fury() -> CardIndex {
    card_index("659dfdbf-5e9d-4828-a967-348cb3bcf05a")
}

#[test]
fn freyalise_creates_mana_elf_destroys_artifact_or_enchantment_and_draws_for_greens() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    assert_eq!(
        baylee_cards::by_index(freyalise_llanowar_s_fury())
            .unwrap()
            .commander,
        baylee_cards_dsl::CommanderRule::ExplicitlyAllowed
    );

    let mut engine = Duel::new(7_090, forest())
        .battlefield(
            0,
            &[freyalise_llanowar_s_fury(), llanowar_elves(), serra_angel()],
        )
        .battlefield(1, &[sol_ring(), gray_ogre()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let freyalise =
        on_battlefield(&engine, p0, freyalise_llanowar_s_fury()).expect("Freyalise deployed");
    let ring = on_battlefield(&engine, p1, sol_ring()).expect("Sol Ring deployed");
    let ogre = on_battlefield(&engine, p1, gray_ogre()).expect("ogre deployed");

    // +2 creates a 1/1 green Elf Druid with "{T}: Add {G}."
    activate(&mut engine, p0, freyalise_llanowar_s_fury(), 0);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, freyalise, CounterKind::Loyalty), 5);
    let tokens = tokens_of(&engine, p0);
    assert_eq!(tokens.len(), 1);
    let druid = tokens[0];
    assert_eq!(pt(&engine, druid), (1, 1));
    let d_chars = engine.state().object(druid).unwrap().characteristics();
    assert!(d_chars.colors.contains(baylee_core::color::Color::Green));
    assert!(
        d_chars
            .subtypes
            .contains(baylee_core::generated::subtypes::creature::ELF)
    );
    assert!(
        d_chars
            .subtypes
            .contains(baylee_core::generated::subtypes::creature::DRUID)
    );

    // Next turn, Druid taps for {G}; -2 destroys target artifact or enchantment (not creature).
    cross_into_the_next_own_main(&mut engine, p0);
    engine
        .apply(
            p0,
            PlayerAction::ActivateAbility {
                source: druid,
                ability_index: 0,
            },
        )
        .unwrap();
    assert_eq!(
        engine.state().players[0]
            .mana_pool
            .available(ManaColor::Green),
        1
    );

    activate(&mut engine, p0, freyalise_llanowar_s_fury(), 1);
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected ChooseTargets, got {:?}", engine.pending());
    };
    assert!(options.contains(&ring));
    assert!(!options.contains(&ogre));
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![ring],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(in_graveyard(&engine, p1, sol_ring()).is_some());

    // -6 draws a card for each green creature you control (Elves + Druid = 2, Angel ignored).
    cross_into_the_next_own_main(&mut engine, p0);
    add_loyalty(&mut engine, p0, freyalise, 3);
    let lib_before = library_size(&engine, p0);
    activate(&mut engine, p0, freyalise_llanowar_s_fury(), 2);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(library_size(&engine, p0), lib_before - 2);
}
