use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index::{
    AMBUSH_VIPER, GIANT_GROWTH, LLANOWAR_ELVES, STREET_WRAITH, TORMOD_S_CRYPT,
};
use baylee_engine::turn::{Phase, Step};

#[test]
fn hand_to_hand_locks_instants_and_nonmana_activations_for_both_players_in_combat() {
    let (active, opponent) = (PlayerId::new(0), PlayerId::new(1));
    let enchantment = card_index("bf45f579-539c-4ffe-89df-4896a394158f");
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[forest(), LLANOWAR_ELVES, TORMOD_S_CRYPT])
        .battlefield(1, &[forest(), TORMOD_S_CRYPT])
        .hand(0, &[enchantment, GIANT_GROWTH, STREET_WRAITH, AMBUSH_VIPER])
        .hand(1, &[GIANT_GROWTH, STREET_WRAITH, AMBUSH_VIPER])
        .house_rules(baylee_core::preset::HouseRules {
            rules_revision: baylee_core::preset::RULES_REVISION,
            ..baylee_core::preset::HouseRules::default()
        })
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, active);
    lk::float(&mut engine, active, &[(ManaColor::Red, 3)]);
    cast_with_floating(&mut engine, active, enchantment);
    pass_until(&mut engine, |e| at_rest(e, active));
    let growth = in_hand(&engine, active, GIANT_GROWTH).unwrap();
    assert!(matches!(engine.pending(), Pending::Priority { legal, .. }
        if legal.payable.contains(&growth) && !legal.castable.contains(&growth)));

    for seat in [active, opponent] {
        pass_until(&mut engine, |e| at_rest(e, seat));
        lk::float(&mut engine, seat, &[(ManaColor::Green, 2)]);
        assert_combat_offers(&engine, seat, false, true);
    }

    pass_until(&mut engine, |e| {
        e.state().turn.step == Step::CombatBegin && at_rest(e, active)
    });
    assert!(matches!(engine.pending(), Pending::Priority { legal, .. }
        if !legal.payable.contains(&growth) && !legal.castable.contains(&growth)));
    lk::float(&mut engine, active, &[(ManaColor::Green, 2)]);
    assert_combat_offers(&engine, active, true, true);
    activate(&mut engine, active, LLANOWAR_ELVES, 0);
    assert_eq!(lk::pool_of(&engine, active, ManaColor::Green), 3);
    cast_with_floating(&mut engine, active, AMBUSH_VIPER);
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == opponent),
    );
    lk::float(&mut engine, opponent, &[(ManaColor::Green, 2)]);
    assert_combat_offers(&engine, opponent, true, true);

    pass_until(&mut engine, |e| {
        e.state().turn.step == Step::CombatEnd && at_rest(e, active)
    });
    lk::float(&mut engine, active, &[(ManaColor::Green, 2)]);
    assert_combat_offers(&engine, active, true, false);

    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain && at_rest(e, active)
    });
    lk::float(&mut engine, active, &[(ManaColor::Green, 2)]);
    assert_combat_offers(&engine, active, false, false);
}

fn assert_combat_offers(
    engine: &Engine<RegistryLookup>,
    seat: PlayerId,
    restricted: bool,
    has_viper_in_hand: bool,
) {
    let Pending::Priority { player, legal, .. } = engine.pending() else {
        panic!("expected priority");
    };
    assert_eq!(*player, seat);
    let growth = in_hand(engine, seat, GIANT_GROWTH).unwrap();
    let wraith = in_hand(engine, seat, STREET_WRAITH).unwrap();
    let crypt = on_battlefield(engine, seat, TORMOD_S_CRYPT).unwrap();
    let forest = on_battlefield(engine, seat, forest()).unwrap();
    assert_eq!(legal.castable.contains(&growth), !restricted);
    assert!(!legal.payable.contains(&growth));
    assert_eq!(
        legal.abilities.iter().any(|(source, _)| *source == wraith),
        !restricted,
        "cycling is a nonmana activated ability in hand"
    );
    assert_eq!(
        legal.abilities.iter().any(|(source, _)| *source == crypt),
        !restricted,
        "exiling a graveyard is a nonmana activated ability on the battlefield"
    );
    assert!(legal.mana_abilities.contains(&forest));
    if has_viper_in_hand {
        let viper = in_hand(engine, seat, AMBUSH_VIPER).unwrap();
        assert!(legal.castable.contains(&viper));
    }
}
