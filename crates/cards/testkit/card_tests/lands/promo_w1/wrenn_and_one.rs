//! `cards/sets/2024-q3/src/mb2/wrenn_and_one.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn wrenn_and_one() -> CardIndex {
    card_index("7b587921-00d3-42c0-b295-b62310173390")
}

#[test]
fn wrenn_and_one_grants_mana_until_next_turn_and_creates_squirrel_token() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(6_340, forest())
        .hand(0, &[wrenn_and_one()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let wrenn = play_land(&mut engine, p0, wrenn_and_one());
    assert!(!entered_tapped(&engine, wrenn));
    assert_eq!(counters_on(&engine, wrenn, CounterKind::Loyalty), 1);
    assert!(!priority_offer(&engine).abilities.contains(&(wrenn, 2)));

    let chars = engine.state().object(wrenn).unwrap().characteristics();
    assert!(chars.types.contains(TypeSet::LAND));
    assert!(chars.types.contains(TypeSet::PLANESWALKER));
    assert!(
        chars
            .subtypes
            .contains(baylee_core::generated::subtypes::planeswalker::WRENN)
    );

    // +1 grants "{T}: Add {G}" through opponent's turn, then expires on your next turn.
    activate(&mut engine, p0, wrenn_and_one(), 0);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, wrenn, CounterKind::Loyalty), 2);

    let granted_idx = priority_offer(&engine)
        .abilities
        .iter()
        .copied()
        .find_map(|(src, idx)| {
            (src == wrenn && baylee_engine::choice::granted_slot(idx).is_some()).then_some(idx)
        })
        .expect("granted green mana ability");

    reach_their_main_phase(&mut engine, p1);
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == p0),
    );
    assert!(
        priority_offer(&engine)
            .abilities
            .contains(&(wrenn, granted_idx))
    );
    engine
        .apply(
            p0,
            PlayerAction::ActivateAbility {
                source: wrenn,
                ability_index: granted_idx,
            },
        )
        .unwrap();
    assert_eq!(
        engine.state().players[0]
            .mana_pool
            .available(ManaColor::Green),
        1
    );
    assert!(is_tapped(&engine, wrenn));

    cross_into_the_next_own_main(&mut engine, p0);
    assert!(!is_tapped(&engine, wrenn));
    assert!(
        !priority_offer(&engine)
            .abilities
            .iter()
            .any(|&(src, idx)| src == wrenn && baylee_engine::choice::granted_slot(idx).is_some())
    );

    // -1 creates a 1/1 green Squirrel creature token.
    activate(&mut engine, p0, wrenn_and_one(), 1);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, wrenn, CounterKind::Loyalty), 1);

    let tokens = tokens_of(&engine, p0);
    assert_eq!(tokens.len(), 1);
    let squirrel = tokens[0];
    assert_eq!(pt(&engine, squirrel), (1, 1));
    let sq_chars = engine.state().object(squirrel).unwrap().characteristics();
    assert!(sq_chars.colors.contains(baylee_core::color::Color::Green));
    assert!(
        sq_chars
            .subtypes
            .contains(baylee_core::generated::subtypes::creature::SQUIRREL)
    );
}

#[test]
fn wrenn_and_one_emblem_adds_green_for_each_creature_at_precombat_main() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(6_341, forest())
        .battlefield(0, &[llanowar_elves(), katara_the_fearless()])
        .hand(0, &[wrenn_and_one()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let wrenn = play_land(&mut engine, p0, wrenn_and_one());
    for _ in 0..3 {
        activate(&mut engine, p0, wrenn_and_one(), 0);
        pass_until(&mut engine, stack_is_empty);
        cross_into_the_next_own_main(&mut engine, p0);
    }
    assert_eq!(counters_on(&engine, wrenn, CounterKind::Loyalty), 4);
    assert!(priority_offer(&engine).abilities.contains(&(wrenn, 2)));

    activate(&mut engine, p0, wrenn_and_one(), 2);
    pass_until(&mut engine, stack_is_empty);
    assert!(in_graveyard(&engine, p0, wrenn_and_one()).is_some());
    assert!(
        !engine
            .state()
            .zones
            .list(ZoneLocation::Command(p0))
            .is_empty()
    );

    // Does not trigger in opponent's precombat main.
    reach_their_main_phase(&mut engine, p1);
    assert_eq!(
        engine.state().players[0]
            .mana_pool
            .available(ManaColor::Green),
        0
    );

    // Triggers at beginning of your precombat main for 2 creatures -> adds {G}{G}.
    cross_into_the_next_own_main(&mut engine, p0);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(
        engine.state().players[0]
            .mana_pool
            .available(ManaColor::Green),
        2
    );

    // Does not trigger again in your postcombat main.
    pass_until(&mut engine, |e| {
        e.state().turn.active == p0
            && matches!(e.state().turn.phase, Phase::SecondMain)
            && stack_is_empty(e)
    });
    assert_eq!(
        engine.state().players[0]
            .mana_pool
            .available(ManaColor::Green),
        0
    );
}
