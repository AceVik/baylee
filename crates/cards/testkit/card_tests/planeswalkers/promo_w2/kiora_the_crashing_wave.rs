//! `cards/sets/2014/src/bng/kiora_the_crashing_wave.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn kiora_the_crashing_wave() -> CardIndex {
    card_index("58cc2097-f4b4-4695-9076-78666050cdb6")
}

#[test]
fn kiora_prevents_damage_on_opposing_permanent_and_grants_extra_land_drop() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(7_170, forest())
        .battlefield(0, &[kiora_the_crashing_wave(), llanowar_elves()])
        .battlefield(1, &[gray_ogre()])
        .hand(0, &[lightning_bolt(), forest(), forest()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let elves = on_battlefield(&engine, p0, llanowar_elves()).expect("elves deployed");
    let ogre = on_battlefield(&engine, p1, gray_ogre()).expect("ogre deployed");

    // +1 prevents all damage to and by target permanent an opponent controls until your next turn.
    activate(&mut engine, p0, kiora_the_crashing_wave(), 0);
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected ChooseTargets, got {:?}", engine.pending());
    };
    assert!(options.contains(&ogre));
    assert!(!options.contains(&elves));
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![ogre],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    float_mana(&mut engine, p0, ManaColor::Red, 1);
    cast_from_hand(&mut engine, p0, lightning_bolt());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![ogre],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(on_battlefield(&engine, p1, gray_ogre()).is_some());

    // Prevented opponent creature deals 0 combat damage on opponent's turn.
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p1),
    );
    engine
        .apply(
            p1,
            PlayerAction::DeclareAttackers {
                attackers: vec![(ogre, Defender::Player(p0))],
            },
        )
        .unwrap();
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseBlockers { player, .. } if *player == p0),
    );
    engine
        .apply(p0, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();

    // -1 draws a card and allows playing an additional land this turn.
    cross_into_the_next_own_main(&mut engine, p0);
    assert_eq!(engine.state().players[0].life, 20);
    let lib_before = library_size(&engine, p0);
    activate(&mut engine, p0, kiora_the_crashing_wave(), 1);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(library_size(&engine, p0), lib_before - 1);

    play_land(&mut engine, p0, forest());
    play_land(&mut engine, p0, forest());
    assert_eq!(all_on_battlefield(&engine, p0, forest()).len(), 2);
}

#[test]
fn kiora_emblem_spawns_kraken_at_your_end_step_only() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(7_171, forest())
        .battlefield(0, &[kiora_the_crashing_wave()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let kiora = on_battlefield(&engine, p0, kiora_the_crashing_wave()).expect("Kiora deployed");
    add_loyalty(&mut engine, p0, kiora, 3);
    activate(&mut engine, p0, kiora_the_crashing_wave(), 2);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(tokens_of(&engine, p0).len(), 0);

    reach_their_main_phase(&mut engine, p1);
    let krakens = tokens_of(&engine, p0);
    assert_eq!(krakens.len(), 1);
    assert_eq!(pt(&engine, krakens[0]), (9, 9));
    let k_chars = engine.state().object(krakens[0]).unwrap().characteristics();
    assert!(k_chars.colors.contains(baylee_core::color::Color::Blue));
    assert!(
        k_chars
            .subtypes
            .contains(baylee_core::generated::subtypes::creature::KRAKEN)
    );

    cross_into_the_next_own_main(&mut engine, p0);
    assert_eq!(tokens_of(&engine, p0).len(), 1);
}
