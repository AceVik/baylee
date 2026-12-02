//! Behavioral Oracle tests for Wave 29 `BecomesTargetEx` creatures:
//! Daru Spiritualist, Heartfire Hero, Emberheart Challenger, Mouse Trapper,
//! Kira Great Glass-Spinner, Angelic Cub, Goldspan Dragon, Reality Smasher,
//! Stormchaser Drake, Venerated Rotpriest, Horobi Death's Wail, Willbreaker,
//! and King of the Oathbreakers.
#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_cards_dsl::CounterKind;
use baylee_core::generated::index;

use baylee_engine::object::Status;
use baylee_engine::zone::ZoneLocation;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn aim_obj(e: &mut Engine<RegistryLookup>, target: ObjectId) {
    let Pending::ChooseTargets { player, .. } = *e.pending() else {
        panic!("expected ChooseTargets, got {:?}", e.pending());
    };
    e.apply(
        player,
        PlayerAction::ChooseObjects {
            objects: vec![target],
        },
    )
    .unwrap();
}

#[test]
fn daru_spiritualist_pumps_targeted_cleric_toughness_only() {
    let mut e = Duel::new(29_301, plains())
        .battlefield(
            0,
            &[
                card_index("e58a5631-dd00-4b1b-a2aa-2558bb0ff62f"),
                index::GRIZZLY_BEARS,
            ],
        )
        .battlefield(1, &[index::MOUNTAIN, index::MOUNTAIN])
        .hand(1, &[index::SHOCK, index::SHOCK])
        .start();
    keep_mulligans(&mut e);
    reach_their_main_phase(&mut e, P1);

    let cleric =
        on_battlefield(&e, P0, card_index("e58a5631-dd00-4b1b-a2aa-2558bb0ff62f")).unwrap();
    let bear = on_battlefield(&e, P0, index::GRIZZLY_BEARS).unwrap();

    // Shocking Daru Spiritualist (a 1/1 Cleric) gives it +0/+2 -> 1/3, surviving 2 damage!
    cast_from_hand(&mut e, P1, index::SHOCK);
    aim_obj(&mut e, cleric);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(e.state().object(cleric).unwrap().zone, Zone::Battlefield);

    // Shocking non-Cleric Grizzly Bears (2/2) does NOT trigger -> Bear dies!
    cast_from_hand(&mut e, P1, index::SHOCK);
    aim_obj(&mut e, bear);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(e.state().object(bear).unwrap().zone, Zone::Graveyard);
}

#[test]
fn heartfire_hero_valiant_once_per_turn_and_death_damage() {
    let mut e = Duel::new(29_302, forest())
        .battlefield(
            0,
            &[
                card_index("49e1e202-37bf-46ed-93d1-1adb13726039"),
                forest(),
                forest(),
                index::MOUNTAIN,
            ],
        )
        .hand(
            0,
            &[
                index::GIANT_GROWTH,
                index::GIANT_GROWTH,
                index::LIGHTNING_BOLT,
            ],
        )
        .start();
    keep_mulligans(&mut e);
    reach_their_main_phase(&mut e, P0);

    let hero = on_battlefield(&e, P0, card_index("49e1e202-37bf-46ed-93d1-1adb13726039")).unwrap();
    cast_from_hand(&mut e, P0, index::GIANT_GROWTH);
    aim_obj(&mut e, hero);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(
        e.state()
            .object(hero)
            .unwrap()
            .counters
            .get(CounterKind::P1P1),
        1
    );

    // Second own targeting same turn: no second counter.
    cast_from_hand(&mut e, P0, index::GIANT_GROWTH);
    aim_obj(&mut e, hero);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(
        e.state()
            .object(hero)
            .unwrap()
            .counters
            .get(CounterKind::P1P1),
        1
    );
    // Power is 1 + 1 (counter) + 3 + 3 = 8!
    assert_eq!(power_of(&e, hero), Some(8));

    // Kill Heartfire Hero next turn (when it's a 2/2) -> deals 2 damage to opponent!
    reach_their_main_phase(&mut e, P1);
    reach_their_main_phase(&mut e, P0);
    cast_from_hand(&mut e, P0, index::LIGHTNING_BOLT);
    aim_obj(&mut e, hero);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(e.state().object(hero).unwrap().zone, Zone::Graveyard);
    // On P0's new turn, targeting with Lightning Bolt triggers Valiant FIRST (+1/+1 -> 3/3) so it survives Bolt!
    // Wait: Hero was 2/2 + 1/1 counter = 3/3 -> 3 damage from Bolt STILL kills a 3/3!
    // And dies trigger deals its power (3) to P1!
    assert_eq!(e.state().players[1].life, 17);
}

#[test]
fn emberheart_challenger_valiant_exiles_top_once_per_turn() {
    let mut e = Duel::new(29_303, forest())
        .battlefield(
            0,
            &[
                card_index("5b4b21ed-c24e-4038-83fb-bd7f3c3426cd"),
                forest(),
                forest(),
            ],
        )
        .hand(0, &[index::GIANT_GROWTH, index::GIANT_GROWTH])
        .start();
    keep_mulligans(&mut e);
    reach_their_main_phase(&mut e, P0);

    let mouse = on_battlefield(&e, P0, card_index("5b4b21ed-c24e-4038-83fb-bd7f3c3426cd")).unwrap();
    let exile_before = e
        .state()
        .zones
        .list(ZoneLocation::Exile(P0))
        .iter()
        .filter(|&&id| e.state().object(id).is_some_and(|o| o.owner == P0))
        .count();

    cast_from_hand(&mut e, P0, index::GIANT_GROWTH);
    aim_obj(&mut e, mouse);
    pass_until(&mut e, stack_is_empty);
    let exile_after_1 = e
        .state()
        .zones
        .list(ZoneLocation::Exile(P0))
        .iter()
        .filter(|&&id| e.state().object(id).is_some_and(|o| o.owner == P0))
        .count();
    assert_eq!(exile_after_1, exile_before + 1);

    // Second own spell same turn does NOT exile a second card.
    cast_from_hand(&mut e, P0, index::GIANT_GROWTH);
    aim_obj(&mut e, mouse);
    pass_until(&mut e, stack_is_empty);
    let exile_after_2 = e
        .state()
        .zones
        .list(ZoneLocation::Exile(P0))
        .iter()
        .filter(|&&id| e.state().object(id).is_some_and(|o| o.owner == P0))
        .count();
    assert_eq!(exile_after_2, exile_before + 1);
}

#[test]
fn mouse_trapper_valiant_taps_opponent_creature_first_time_only() {
    let mut e = Duel::new(29_304, forest())
        .battlefield(
            0,
            &[
                card_index("5b0a4530-6e19-41a2-9ea6-e4c8cf85b6c4"),
                forest(),
                forest(),
            ],
        )
        .battlefield(1, &[index::GRIZZLY_BEARS, index::RUNECLAW_BEAR])
        .hand(0, &[index::GIANT_GROWTH, index::GIANT_GROWTH])
        .start();
    keep_mulligans(&mut e);
    reach_their_main_phase(&mut e, P0);

    let trapper =
        on_battlefield(&e, P0, card_index("5b0a4530-6e19-41a2-9ea6-e4c8cf85b6c4")).unwrap();
    let bear1 = on_battlefield(&e, P1, index::GRIZZLY_BEARS).unwrap();
    let bear2 = on_battlefield(&e, P1, index::RUNECLAW_BEAR).unwrap();

    cast_from_hand(&mut e, P0, index::GIANT_GROWTH);
    aim_obj(&mut e, trapper);
    // Valiant trigger asks for target opponent creature to tap.
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseTargets { .. }) || stack_is_empty(eng)
    });
    aim_obj(&mut e, bear1);
    pass_until(&mut e, stack_is_empty);
    assert!(
        e.state()
            .object(bear1)
            .unwrap()
            .status
            .contains(Status::TAPPED)
    );
    assert!(
        !e.state()
            .object(bear2)
            .unwrap()
            .status
            .contains(Status::TAPPED)
    );

    // Second own targeting same turn: no second trigger, bear2 stays untapped.
    cast_from_hand(&mut e, P0, index::GIANT_GROWTH);
    aim_obj(&mut e, trapper);
    pass_until(&mut e, stack_is_empty);
    assert!(
        !e.state()
            .object(bear2)
            .unwrap()
            .status
            .contains(Status::TAPPED)
    );
}

#[test]
fn kira_great_glass_spinner_grants_first_time_counter_to_all_your_creatures() {
    let mut e = Duel::new(29_305, island())
        .battlefield(
            0,
            &[
                card_index("60808c8f-5257-451b-a9b6-389ba51598d5"),
                index::GRIZZLY_BEARS,
            ],
        )
        .battlefield(1, &[index::MOUNTAIN, index::MOUNTAIN])
        .hand(1, &[index::SHOCK, index::SHOCK])
        .start();
    keep_mulligans(&mut e);
    reach_their_main_phase(&mut e, P1);

    let bear = on_battlefield(&e, P0, index::GRIZZLY_BEARS).unwrap();
    // First Shock targeting Bear is countered by Kira's granted ability!
    cast_from_hand(&mut e, P1, index::SHOCK);
    aim_obj(&mut e, bear);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(e.state().object(bear).unwrap().zone, Zone::Battlefield);

    // Second Shock same turn resolves and kills the Bear!
    cast_from_hand(&mut e, P1, index::SHOCK);
    aim_obj(&mut e, bear);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(e.state().object(bear).unwrap().zone, Zone::Graveyard);
}

#[test]
fn angelic_cub_gains_one_counter_per_turn_from_any_targeting() {
    let mut e = Duel::new(29_306, forest())
        .battlefield(
            0,
            &[
                card_index("c8c110db-4d98-4087-a3b0-c7fe88b5e38a"),
                forest(),
                forest(),
            ],
        )
        .hand(0, &[index::GIANT_GROWTH, index::GIANT_GROWTH])
        .start();
    keep_mulligans(&mut e);
    reach_their_main_phase(&mut e, P0);

    let cub = on_battlefield(&e, P0, card_index("c8c110db-4d98-4087-a3b0-c7fe88b5e38a")).unwrap();
    cast_from_hand(&mut e, P0, index::GIANT_GROWTH);
    aim_obj(&mut e, cub);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(
        e.state()
            .object(cub)
            .unwrap()
            .counters
            .get(CounterKind::P1P1),
        1
    );

    // Second targeting same turn does not add another counter.
    cast_from_hand(&mut e, P0, index::GIANT_GROWTH);
    aim_obj(&mut e, cub);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(
        e.state()
            .object(cub)
            .unwrap()
            .counters
            .get(CounterKind::P1P1),
        1
    );
}

#[test]
fn goldspan_dragon_creates_treasure_on_spell_target_not_ability() {
    let mut e = Duel::new(29_307, island())
        .battlefield(0, &[card_index("716b3ea2-45b7-4a8f-af72-de7f4e510eff")])
        .battlefield(1, &[index::PRODIGAL_SORCERER, index::MOUNTAIN])
        .hand(1, &[index::SHOCK])
        .start();
    keep_mulligans(&mut e);
    reach_their_main_phase(&mut e, P1);

    let dragon =
        on_battlefield(&e, P0, card_index("716b3ea2-45b7-4a8f-af72-de7f4e510eff")).unwrap();
    let tim = on_battlefield(&e, P1, index::PRODIGAL_SORCERER).unwrap();

    // Activated ability does NOT create a Treasure.
    e.apply(
        P1,
        PlayerAction::ActivateAbility {
            source: tim,
            ability_index: 0,
        },
    )
    .unwrap();
    aim_obj(&mut e, dragon);
    pass_until(&mut e, stack_is_empty);
    let treasures_after_ability = e
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .filter(|&&id| {
            e.state()
                .object(id)
                .is_some_and(|o| o.controller == P0 && o.card.is_none())
        })
        .count();
    assert_eq!(treasures_after_ability, 0);

    // Spell (Shock) DOES create a Treasure!
    cast_from_hand(&mut e, P1, index::SHOCK);
    aim_obj(&mut e, dragon);
    pass_until(&mut e, stack_is_empty);
    let treasures_after_spell = e
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .filter(|&&id| {
            e.state()
                .object(id)
                .is_some_and(|o| o.controller == P0 && o.card.is_none())
        })
        .count();
    assert_eq!(treasures_after_spell, 1);
}

#[test]
fn reality_smasher_counters_opponent_spell_unless_discard_and_ignores_own_spell() {
    let mut e = Duel::new(29_308, forest())
        .battlefield(
            0,
            &[card_index("17c651c7-da4e-45e9-9a64-fad3e873123d"), forest()],
        )
        .battlefield(1, &[plains()])
        .hand(0, &[index::GIANT_GROWTH])
        .hand(1, &[index::SWORDS_TO_PLOWSHARES])
        .start();
    keep_mulligans(&mut e);
    reach_their_main_phase(&mut e, P0);

    let smasher =
        on_battlefield(&e, P0, card_index("17c651c7-da4e-45e9-9a64-fad3e873123d")).unwrap();
    // Own spell targeting Reality Smasher does NOT trigger.
    cast_from_hand(&mut e, P0, index::GIANT_GROWTH);
    aim_obj(&mut e, smasher);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(power_of(&e, smasher), Some(8));

    // Opponent casts Swords to Plowshares with empty hand after casting -> cannot discard -> countered!
    reach_their_main_phase(&mut e, P1);
    cast_from_hand(&mut e, P1, index::SWORDS_TO_PLOWSHARES);
    aim_obj(&mut e, smasher);
    // If P1 drew a card on their draw step, decline the discard payment!
    pass_until(&mut e, |eng| {
        matches!(
            eng.pending(),
            Pending::YesNo { .. } | Pending::ChooseCards { .. }
        ) || stack_is_empty(eng)
    });
    match *e.pending() {
        Pending::YesNo { player, .. } => {
            e.apply(player, PlayerAction::YesNo(false)).unwrap();
        }
        Pending::ChooseCards { player, .. } => {
            e.apply(player, PlayerAction::ChooseObjects { objects: vec![] })
                .unwrap();
        }
        _ => {}
    }
    pass_until(&mut e, stack_is_empty);
    assert_eq!(
        e.state().object(smasher).unwrap().zone,
        Zone::Battlefield,
        "declining discard counters Swords to Plowshares"
    );
}

#[test]
fn stormchaser_drake_draws_only_on_your_spell_target() {
    let mut e = Duel::new(29_309, forest())
        .battlefield(
            0,
            &[card_index("a9530416-d5fb-4ddd-ae6f-0eefb9f276c5"), forest()],
        )
        .battlefield(1, &[forest()])
        .hand(0, &[index::GIANT_GROWTH])
        .hand(1, &[index::GIANT_GROWTH])
        .start();
    keep_mulligans(&mut e);
    reach_their_main_phase(&mut e, P0);

    let drake = on_battlefield(&e, P0, card_index("a9530416-d5fb-4ddd-ae6f-0eefb9f276c5")).unwrap();
    let hand_before = e.state().zones.list(ZoneLocation::Hand(P0)).len();
    cast_from_hand(&mut e, P0, index::GIANT_GROWTH);
    aim_obj(&mut e, drake);
    pass_until(&mut e, stack_is_empty);
    let hand_after = e.state().zones.list(ZoneLocation::Hand(P0)).len();
    // Cast 1 card, drew 1 card -> net 0 change!
    assert_eq!(hand_after, hand_before);

    // Opponent's spell targeting Stormchaser Drake does NOT draw P0 a card.
    reach_their_main_phase(&mut e, P1);
    let hand_p0_before = e.state().zones.list(ZoneLocation::Hand(P0)).len();
    cast_from_hand(&mut e, P1, index::GIANT_GROWTH);
    aim_obj(&mut e, drake);
    pass_until(&mut e, stack_is_empty);
    let hand_p0_after = e.state().zones.list(ZoneLocation::Hand(P0)).len();
    assert_eq!(hand_p0_after, hand_p0_before);
}

#[test]
fn venerated_rotpriest_gives_poison_on_spell_target_not_ability() {
    let mut e = Duel::new(29_310, forest())
        .battlefield(
            0,
            &[
                card_index("eafd7ba5-691d-4f8d-94bb-70a5612245a1"),
                index::GRIZZLY_BEARS,
            ],
        )
        .battlefield(1, &[index::PRODIGAL_SORCERER, forest()])
        .hand(1, &[index::GIANT_GROWTH])
        .start();
    keep_mulligans(&mut e);
    reach_their_main_phase(&mut e, P1);

    let bear = on_battlefield(&e, P0, index::GRIZZLY_BEARS).unwrap();
    let tim = on_battlefield(&e, P1, index::PRODIGAL_SORCERER).unwrap();

    // Activated ability targeting your creature does NOT give poison.
    e.apply(
        P1,
        PlayerAction::ActivateAbility {
            source: tim,
            ability_index: 0,
        },
    )
    .unwrap();
    aim_obj(&mut e, bear);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(e.state().players[1].poison, 0);

    // Spell targeting your creature DOES give target opponent a poison counter!
    cast_from_hand(&mut e, P1, index::GIANT_GROWTH);
    aim_obj(&mut e, bear);
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseTargets { .. }) || stack_is_empty(eng)
    });
    if let Pending::ChooseTargets { player, .. } = *e.pending() {
        e.apply(
            player,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![P1],
            },
        )
        .unwrap();
    }
    pass_until(&mut e, stack_is_empty);
    assert_eq!(e.state().players[1].poison, 1);
}

#[test]
fn horobi_deaths_wail_destroys_any_creature_targeted_by_ability() {
    let mut e = Duel::new(29_311, swamp())
        .battlefield(
            0,
            &[
                card_index("44e8d51e-0885-49df-a77c-cf4a88e41bc1"),
                index::PRODIGAL_SORCERER,
            ],
        )
        .battlefield(1, &[index::SERRA_ANGEL])
        .start();
    keep_mulligans(&mut e);
    reach_their_main_phase(&mut e, P0);

    let tim = on_battlefield(&e, P0, index::PRODIGAL_SORCERER).unwrap();
    let angel = on_battlefield(&e, P1, index::SERRA_ANGEL).unwrap();
    e.apply(
        P0,
        PlayerAction::ActivateAbility {
            source: tim,
            ability_index: 0,
        },
    )
    .unwrap();
    aim_obj(&mut e, angel);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(e.state().object(angel).unwrap().zone, Zone::Graveyard);
}

#[test]
fn willbreaker_steals_opponent_creature_when_targeted_by_your_ability() {
    let mut e = Duel::new(29_312, island())
        .battlefield(
            0,
            &[
                card_index("7c365041-806f-42d6-a2ff-40e20dd8e9f0"),
                index::PRODIGAL_SORCERER,
            ],
        )
        .battlefield(1, &[index::SERRA_ANGEL])
        .start();
    keep_mulligans(&mut e);
    reach_their_main_phase(&mut e, P0);

    let tim = on_battlefield(&e, P0, index::PRODIGAL_SORCERER).unwrap();
    let angel = on_battlefield(&e, P1, index::SERRA_ANGEL).unwrap();
    e.apply(
        P0,
        PlayerAction::ActivateAbility {
            source: tim,
            ability_index: 0,
        },
    )
    .unwrap();
    aim_obj(&mut e, angel);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(e.state().object(angel).unwrap().controller, P0);
}

#[test]
fn king_of_the_oathbreakers_phases_out_spirit_on_spell_and_makes_token_on_phase_in() {
    let mut e = Duel::new(29_313, plains())
        .battlefield(0, &[card_index("3ee451e7-2b2f-4ce7-af96-540bba555c60")])
        .battlefield(1, &[index::PRODIGAL_SORCERER, plains()])
        .hand(1, &[index::SWORDS_TO_PLOWSHARES])
        .start();
    keep_mulligans(&mut e);
    reach_their_main_phase(&mut e, P1);

    let king = on_battlefield(&e, P0, card_index("3ee451e7-2b2f-4ce7-af96-540bba555c60")).unwrap();
    let tim = on_battlefield(&e, P1, index::PRODIGAL_SORCERER).unwrap();

    // Activated ability does NOT phase out King of the Oathbreakers.
    e.apply(
        P1,
        PlayerAction::ActivateAbility {
            source: tim,
            ability_index: 0,
        },
    )
    .unwrap();
    aim_obj(&mut e, king);
    pass_until(&mut e, stack_is_empty);
    assert!(
        !e.state()
            .object(king)
            .unwrap()
            .status
            .contains(Status::PHASED_OUT)
    );

    // Spell (Swords to Plowshares) phases out King before Swords resolves!
    cast_from_hand(&mut e, P1, index::SWORDS_TO_PLOWSHARES);
    aim_obj(&mut e, king);
    pass_until(&mut e, stack_is_empty);
    assert!(
        e.state()
            .object(king)
            .unwrap()
            .status
            .contains(Status::PHASED_OUT)
    );
    assert_eq!(e.state().object(king).unwrap().zone, Zone::Battlefield);

    // On P0's next untap step, King phases in and creates a tapped 1/1 Spirit token!
    reach_their_main_phase(&mut e, P0);
    assert!(
        !e.state()
            .object(king)
            .unwrap()
            .status
            .contains(Status::PHASED_OUT)
    );
    let spirits: Vec<_> = e
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .filter_map(|&id| e.state().object(id))
        .filter(|o| o.controller == P0 && o.card.is_none())
        .collect();
    assert_eq!(spirits.len(), 1);
    assert!(spirits[0].status.contains(Status::TAPPED));
}
