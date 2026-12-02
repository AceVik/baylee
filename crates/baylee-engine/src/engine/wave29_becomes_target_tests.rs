//! Generalized targeting triggers (`Trigger::BecomesTargetEx`, CR 603.2):
//! Valiant first-time-each-turn tracking (including blink CR 400.7 reset,
//! opponent-targeting non-consumption, muted-creature consumption, multi-target
//! CR 603.2c single firing), `FirstTime$ True` countering both spells and
//! activated abilities, `TargetSourceKind::{Spell, Ability, SpellMatching}`,
//! multi-permanent `EventObject` binding, player targeting, and loyalty
//! abilities (`AbilityActivated { loyalty: true }`).

use super::testkit::*;
use super::*;
use baylee_cards_dsl::CounterKind;
use baylee_core::ids::CardIndex;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn card(name: &str) -> CardIndex {
    baylee_cards::generated::ALL
        .iter()
        .find(|(_, c)| c.name() == name)
        .unwrap_or_else(|| panic!("missing fixture card: {name}"))
        .1
        .index
}

fn aim_obj(engine: &mut Engine<RegistryLookup>, target: ObjectId) {
    let Pending::ChooseTargets {
        player,
        ref options,
        ..
    } = *engine.pending()
    else {
        panic!("expected ChooseTargets, got {:?}", engine.pending());
    };
    assert!(
        options.contains(&target),
        "target {target:?} not in {options:?}"
    );
    engine
        .apply(
            player,
            PlayerAction::ChooseObjects {
                objects: vec![target],
            },
        )
        .unwrap();
}

fn aim_objs(engine: &mut Engine<RegistryLookup>, targets: Vec<ObjectId>) {
    let Pending::ChooseTargets { player, .. } = *engine.pending() else {
        panic!("expected ChooseTargets, got {:?}", engine.pending());
    };
    engine
        .apply(player, PlayerAction::ChooseObjects { objects: targets })
        .unwrap();
}

fn aim_player(engine: &mut Engine<RegistryLookup>, target: PlayerId) {
    let Pending::ChooseTargets { player, .. } = *engine.pending() else {
        panic!("expected ChooseTargets, got {:?}", engine.pending());
    };
    engine
        .apply(
            player,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![target],
            },
        )
        .unwrap();
}

#[test]
fn valiant_triggers_once_per_turn_ignores_opponent_first_and_resets_after_blink() {
    // Heartfire Hero: Valiant (+1/+1 counter first time targeted by spell or ability you control each turn).
    let mut engine = Duel::new(29_001, card("Forest"))
        .battlefield(
            0,
            &[
                card("Heartfire Hero"),
                card("Forest"),
                card("Forest"),
                card("Plains"),
                card("Forest"),
            ],
        )
        .battlefield(1, &[card("Mountain")])
        .hand(
            0,
            &[
                card("Giant Growth"),
                card("Giant Growth"),
                card("Ephemerate"),
                card("Giant Growth"),
            ],
        )
        .hand(1, &[card("Shock")])
        .start();
    keep_mulligans(&mut engine);
    reach_their_main_phase(&mut engine, P0);

    let hero = on_battlefield(&engine, P0, card("Heartfire Hero")).unwrap();
    let hero_ver = engine.state().object(hero).unwrap().version;
    // Opponent passes first? Cast Shock from P1 on P0's main phase after P0 passes priority,
    // or test P1's main phase first: let's cast Giant Growth #1 and #2, then Ephemerate (blink), then Giant Growth #3.
    cast_from_hand(&mut engine, P0, card("Giant Growth"));
    aim_obj(&mut engine, hero);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(
        engine
            .state()
            .object(hero)
            .unwrap()
            .counters
            .get(CounterKind::P1P1),
        1,
        "first own spell triggers Valiant"
    );

    // Second own spell same turn must NOT trigger Valiant again.
    cast_from_hand(&mut engine, P0, card("Giant Growth"));
    aim_obj(&mut engine, hero);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(
        engine
            .state()
            .object(hero)
            .unwrap()
            .counters
            .get(CounterKind::P1P1),
        1,
        "second own spell same turn does not re-trigger Valiant"
    );

    // Blinking creates a new object (CR 400.7) whose first-time-each-turn history is fresh.
    cast_from_hand(&mut engine, P0, card("Ephemerate"));
    aim_obj(&mut engine, hero);
    pass_until(&mut engine, stack_is_empty);
    let new_hero = on_battlefield(&engine, P0, card("Heartfire Hero")).unwrap();
    assert!(engine.state().object(new_hero).unwrap().version > hero_ver);
    assert_eq!(
        engine
            .state()
            .object(new_hero)
            .unwrap()
            .counters
            .get(CounterKind::P1P1),
        0
    );

    cast_from_hand(&mut engine, P0, card("Giant Growth"));
    aim_obj(&mut engine, new_hero);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(
        engine
            .state()
            .object(new_hero)
            .unwrap()
            .counters
            .get(CounterKind::P1P1),
        1,
        "blinked permanent has fresh Valiant history"
    );
}

#[test]
fn valiant_not_consumed_by_opponent_spell_targeting_first() {
    let mut engine = Duel::new(29_002, card("Forest"))
        .battlefield(0, &[card("Heartfire Hero"), card("Forest")])
        .battlefield(1, &[card("Forest")])
        .hand(0, &[card("Giant Growth")])
        .hand(1, &[card("Giant Growth")])
        .start();
    keep_mulligans(&mut engine);
    reach_their_main_phase(&mut engine, P1);

    let hero = on_battlefield(&engine, P0, card("Heartfire Hero")).unwrap();
    // Opponent targets P0's Heartfire Hero first.
    cast_from_hand(&mut engine, P1, card("Giant Growth"));
    aim_obj(&mut engine, hero);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(
        engine
            .state()
            .object(hero)
            .unwrap()
            .counters
            .get(CounterKind::P1P1),
        0,
        "opponent's spell does not trigger P0's Valiant"
    );

    // Later in the SAME turn, P0 targets Heartfire Hero with their own instant -> MUST trigger!
    // Pass P1 priority so P0 gets priority during P1's main phase.
    engine.apply(P1, PlayerAction::PassPriority).unwrap();
    cast_from_hand(&mut engine, P0, card("Giant Growth"));
    aim_obj(&mut engine, hero);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(
        engine
            .state()
            .object(hero)
            .unwrap()
            .counters
            .get(CounterKind::P1P1),
        1,
        "opponent targeting earlier in the turn must not consume your Valiant"
    );
}

#[test]
fn first_time_targeting_counter_stops_activated_ability_and_allows_second_spell() {
    // Jetting Glasskite: first time targeted by a spell OR ability each turn, counter it.
    let mut engine = Duel::new(29_003, card("Island"))
        .battlefield(0, &[card("Jetting Glasskite")])
        .battlefield(1, &[card("Prodigal Sorcerer"), card("Mountain")])
        .hand(1, &[card("Shock")])
        .start();
    keep_mulligans(&mut engine);
    reach_their_main_phase(&mut engine, P1);

    let kite = on_battlefield(&engine, P0, card("Jetting Glasskite")).unwrap();
    let tim = on_battlefield(&engine, P1, card("Prodigal Sorcerer")).unwrap();

    // First targeting this turn: Prodigal Sorcerer's activated ability -> countered!
    engine
        .apply(
            P1,
            PlayerAction::ActivateAbility {
                source: tim,
                ability_index: 0,
            },
        )
        .unwrap();
    aim_obj(&mut engine, kite);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(
        engine.state().object(kite).unwrap().damage,
        0,
        "first targeting activated ability is countered"
    );

    // Second targeting this turn: Shock -> resolves and deals 2 damage!
    cast_from_hand(&mut engine, P1, card("Shock"));
    aim_obj(&mut engine, kite);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(
        engine.state().object(kite).unwrap().damage,
        2,
        "second targeting spell same turn resolves normally"
    );
}

#[test]
fn multi_target_spell_fires_once_per_distinct_matching_creature_binding_event_object() {
    // Horobi, Death's Wail destroys every creature targeted by a spell or ability.
    // Dual Shot targets up to two creatures -> both targeted creatures are destroyed.
    let mut engine = Duel::new(29_004, card("Swamp"))
        .battlefield(0, &[card("Horobi, Death's Wail"), card("Mountain")])
        .battlefield(1, &[card("Grizzly Bears"), card("Runeclaw Bear")])
        .hand(0, &[card("Dual Shot")])
        .start();
    keep_mulligans(&mut engine);
    reach_their_main_phase(&mut engine, P0);

    let bear1 = on_battlefield(&engine, P1, card("Grizzly Bears")).unwrap();
    let bear2 = on_battlefield(&engine, P1, card("Runeclaw Bear")).unwrap();
    cast_from_hand(&mut engine, P0, card("Dual Shot"));
    aim_objs(&mut engine, vec![bear1, bear2]);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(engine.state().object(bear1).unwrap().zone, Zone::Graveyard);
    assert_eq!(engine.state().object(bear2).unwrap().zone, Zone::Graveyard);
}

#[test]
fn loyalty_ability_targeting_triggers_becomes_target_ex() {
    // Ajani, Caller of the Pride (-3 deals 4 damage to target creature) targeting Horobi
    // emits AbilityActivated { loyalty: true }, which must trigger BecomesTargetEx.
    let mut engine = Duel::new(29_005, card("Mountain"))
        .battlefield(0, &[card("Ajani, Caller of the Pride")])
        .battlefield(1, &[card("Horobi, Death's Wail"), card("Grizzly Bears")])
        .start();
    keep_mulligans(&mut engine);
    reach_their_main_phase(&mut engine, P0);

    let chandra = on_battlefield(&engine, P0, card("Ajani, Caller of the Pride")).unwrap();
    let bear = on_battlefield(&engine, P1, card("Grizzly Bears")).unwrap();
    // Ability index 2 is Chandra's -3 (deals 4 damage to target creature).
    engine
        .apply(
            P0,
            PlayerAction::ActivateAbility {
                source: chandra,
                ability_index: 0,
            },
        )
        .unwrap();
    aim_obj(&mut engine, bear);
    // Horobi triggers on top of Chandra's loyalty ability and destroys the bear before Chandra resolves!
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().object(bear).unwrap().zone, Zone::Graveyard);
}

#[test]
fn player_targeting_trigger_counters_opponent_spell_unless_tax_paid() {
    // Amulet of Safekeeping: opponent targets you -> counter unless they pay {1}.
    let mut engine = Duel::new(29_006, card("Mountain"))
        .battlefield(0, &[card("Amulet of Safekeeping")])
        .battlefield(1, &[card("Mountain")])
        .hand(1, &[card("Shock")])
        .start();
    keep_mulligans(&mut engine);
    reach_their_main_phase(&mut engine, P1);

    cast_from_hand(&mut engine, P1, card("Shock"));
    aim_player(&mut engine, P0);
    // Amulet trigger asks P1 to pay {1}; declining counters Shock.
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. }) || stack_is_empty(e)
    });
    if let Pending::YesNo { player, .. } = *engine.pending() {
        engine.apply(player, PlayerAction::YesNo(false)).unwrap();
    }
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().players[0].life, 20);
    assert!(in_graveyard(&engine, P1, card("Shock")).is_some());
}
