use super::*;
use baylee_core::ids::{Defender, PrintRef};
use baylee_core::preset::{DeckEntry, FormatId, GamePreset, PrintInfo, SeatController, SeatSpec};

fn table() -> Engine<RegistryLookup> {
    let entry = |card| DeckEntry {
        card,
        print: PrintRef::new(0),
        rule_print: None,
        choices: baylee_core::card_metadata::DeckChoices::default(),
    };
    let seat = SeatSpec {
        controller: SeatController::Open,
        capabilities: baylee_core::preset::SeatCapabilities::default(),
        deck: vec![entry(forest()); 99],
        sideboard: Vec::new(),
        commanders: vec![entry(katara())],
        starting_hand: Some(Vec::new()),
        starting_battlefield: [forest(), plains(), island()].map(entry).to_vec(),
        starting_life: Some(40),
        emblems: Vec::new(),
        team: None,
    };
    let mut rules = crate::engine::testkit::house_rules();
    rules.starting_player = Some(0);
    rules.modes.same_deck = true;
    let preset = GamePreset {
        format: FormatId::Commander,
        house_rules: rules,
        seed: 11,
        seats: vec![seat; 4],
        modifiers: Vec::new(),
        prints: vec![PrintInfo {
            scryfall_id: uuid::Uuid::nil(),
            lang: "EN".into(),
            finish: baylee_core::preset::Finish::Normal,
        }],
        rules: baylee_core::card_metadata::RulesMetadata::default(),
    };
    Engine::new(&preset, RegistryLookup).unwrap()
}

/// CR 704.5j checks one controller at a time. CR 903.10a counts a
/// particular commander's damage to a particular player, even here.
#[test]
fn four_identical_commanders_play_to_the_last_survivor() {
    let mut engine = table();
    keep_mulligans(&mut engine);
    let players = [0, 1, 2, 3].map(PlayerId::new);
    let leaders = players.map(|p| commander_of(&engine, p));
    for (player, card) in players.into_iter().zip(leaders) {
        run_along(&mut engine, |e| own_main_phase(e, player));
        tap_all_mana(&mut engine, player);
        engine
            .apply(player, PlayerAction::CastSpell { card })
            .unwrap();
        run_along(&mut engine, |e| resolved_and_back_to(e, player, katara()));
    }
    for (owner, card) in players.into_iter().zip(leaders) {
        assert_eq!(on_battlefield(&engine, owner, katara()), Some(card));
    }

    // P4 takes a hit from P2 first. The hit would be lethal if all
    // copies counted together. P1 must deal 21 separately to each player.
    let swing = |engine: &mut Engine<RegistryLookup>, from: usize, to: usize| {
        let actor = players[from];
        let card = leaders[from];
        run_along(engine, |e| {
            matches!(e.pending(),
                Pending::ChooseAttackers { player, attackers, defenders, .. }
                if *player == actor && attackers.contains(&card)
                    && defenders.contains(&Defender::Player(players[to])))
        });
        engine
            .apply(
                actor,
                PlayerAction::DeclareAttackers {
                    attackers: vec![(card, Defender::Player(players[to]))],
                },
            )
            .unwrap();
        run_along(engine, |e| {
            matches!(e.pending(), Pending::GameOver(_)) || e.state().turn.active != actor
        });
    };
    swing(&mut engine, 1, 3);
    let hit = engine.state().players[3].commander_damage[0].1;
    assert!((1..=10).contains(&hit));
    let before_lethal = 20 / hit;
    for target in [3, 2, 1] {
        for _ in 0..before_lethal {
            swing(&mut engine, 0, target);
        }
        let tally = &engine.state().players[target].commander_damage;
        assert!(tally.contains(&(leaders[0], before_lethal * hit)));
        if target == 3 {
            assert!(tally.contains(&(leaders[1], hit)));
            assert!(tally.iter().map(|(_, damage)| damage).sum::<u16>() >= 21);
        }
        assert!(!engine.state().players[target].has_lost());
        swing(&mut engine, 0, target);
        assert!(engine.state().players[target].life > 0);
        assert!(engine.journal().entries().iter().any(|entry| matches!(
            entry.event,
            crate::event::GameEvent::PlayerLost {
                player,
                reason: crate::event::LossReason::CommanderDamage
            } if player == players[target]
        )));
    }
    let Pending::GameOver(result) = engine.pending() else {
        panic!("no winner")
    };
    assert_eq!(result.winner, Some(crate::win::Victor::Player(players[0])));
}
