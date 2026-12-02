//! Behavioral Oracle tests for Wave 29 `BecomesTargetEx` enchantments:
//! Forsaken Wastes, Cowardice, Cloud Cover, and Wild Defiance.
#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index;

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
fn forsaken_wastes_drains_on_spell_target_ignores_ability_and_blocks_lifegain() {
    let mut e = Duel::new(29_101, swamp())
        .battlefield(0, &[card_index("b9e61e68-9dc8-4295-95dc-dd66a0907c8c")])
        .battlefield(
            1,
            &[
                plains(),
                plains(),
                plains(),
                plains(),
                index::SEAL_OF_CLEANSING,
            ],
        )
        .hand(1, &[index::DISENCHANT, index::REVITALIZE])
        .start();
    keep_mulligans(&mut e);
    reach_their_main_phase(&mut e, P1);

    // P1 lost 1 life at their upkeep (20 -> 19).
    let after_upkeep = life_of(&e, P1);
    assert_eq!(after_upkeep, 19);

    // Revitalize cannot gain life because Forsaken Wastes forbids lifegain.
    cast_from_hand(&mut e, P1, index::REVITALIZE);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(life_of(&e, P1), 19, "players can't gain life");

    // Casting Disenchant targeting Forsaken Wastes triggers the 5-life loss.
    let wastes =
        on_battlefield(&e, P0, card_index("b9e61e68-9dc8-4295-95dc-dd66a0907c8c")).unwrap();
    cast_from_hand(&mut e, P1, index::DISENCHANT);
    aim_obj(&mut e, wastes);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(life_of(&e, P1), 14, "spell targeting wastes costs 5 life");
    assert_eq!(e.state().object(wastes).unwrap().zone, Zone::Graveyard);

    // Second scenario: activating Seal of Cleansing targeting Forsaken Wastes is an ABILITY, not a spell.
    let mut e2 = Duel::new(29_102, swamp())
        .battlefield(0, &[card_index("b9e61e68-9dc8-4295-95dc-dd66a0907c8c")])
        .battlefield(1, &[index::SEAL_OF_CLEANSING])
        .start();
    keep_mulligans(&mut e2);
    reach_their_main_phase(&mut e2, P1);
    let life_before = life_of(&e2, P1);
    let wastes2 =
        on_battlefield(&e2, P0, card_index("b9e61e68-9dc8-4295-95dc-dd66a0907c8c")).unwrap();
    let seal = on_battlefield(&e2, P1, index::SEAL_OF_CLEANSING).unwrap();
    e2.apply(
        P1,
        PlayerAction::ActivateAbility {
            source: seal,
            ability_index: 0,
        },
    )
    .unwrap();
    aim_obj(&mut e2, wastes2);
    pass_until(&mut e2, stack_is_empty);
    assert_eq!(
        life_of(&e2, P1),
        life_before,
        "activated ability targeting Forsaken Wastes does not cause 5 life loss"
    );
    assert_eq!(e2.state().object(wastes2).unwrap().zone, Zone::Graveyard);
}

#[test]
fn cowardice_bounces_any_targeted_creature_before_spell_resolves() {
    let mut e = Duel::new(29_103, island())
        .battlefield(
            0,
            &[
                card_index("2692dd66-c200-4d0b-9427-30deaa2342ab"),
                index::MOUNTAIN,
            ],
        )
        .battlefield(1, &[index::GRIZZLY_BEARS])
        .hand(0, &[index::SHOCK])
        .start();
    keep_mulligans(&mut e);
    reach_their_main_phase(&mut e, P0);

    let bear = on_battlefield(&e, P1, index::GRIZZLY_BEARS).unwrap();
    cast_from_hand(&mut e, P0, index::SHOCK);
    aim_obj(&mut e, bear);
    pass_until(&mut e, stack_is_empty);

    // Cowardice bounced the Bear to P1's hand before Shock could kill it.
    assert_eq!(e.state().object(bear).unwrap().zone, Zone::Hand);
}

#[test]
fn cloud_cover_optionally_bounces_other_permanent_on_opponent_target_only() {
    let mut e = Duel::new(29_104, plains())
        .battlefield(
            0,
            &[
                card_index("a4cd8dd1-adb9-4c4c-bda9-6f6b6c167702"),
                index::GRIZZLY_BEARS,
                forest(),
            ],
        )
        .battlefield(1, &[index::MOUNTAIN])
        .hand(0, &[index::GIANT_GROWTH])
        .hand(1, &[index::SHOCK])
        .start();
    keep_mulligans(&mut e);
    reach_their_main_phase(&mut e, P0);

    // Own spell targeting Grizzly Bears does NOT trigger Cloud Cover.
    let bear = on_battlefield(&e, P0, index::GRIZZLY_BEARS).unwrap();
    cast_from_hand(&mut e, P0, index::GIANT_GROWTH);
    aim_obj(&mut e, bear);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(e.state().object(bear).unwrap().zone, Zone::Battlefield);

    // Opponent targeting Grizzly Bears triggers optional bounce; accepting saves it!
    reach_their_main_phase(&mut e, P1);
    cast_from_hand(&mut e, P1, index::SHOCK);
    aim_obj(&mut e, bear);
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::YesNo { .. }) || stack_is_empty(eng)
    });
    assert!(matches!(e.pending(), Pending::YesNo { player, .. } if *player == P0));
    e.apply(P0, PlayerAction::YesNo(true)).unwrap();
    pass_until(&mut e, stack_is_empty);
    assert_eq!(e.state().object(bear).unwrap().zone, Zone::Hand);
}

#[test]
fn wild_defiance_pumps_creature_on_instant_or_sorcery_but_not_ability() {
    let mut e = Duel::new(29_105, forest())
        .battlefield(
            0,
            &[
                card_index("76703951-f42f-4e1d-af51-e1e06a89bd5e"),
                index::GRIZZLY_BEARS,
            ],
        )
        .battlefield(1, &[index::PRODIGAL_SORCERER, index::MOUNTAIN])
        .hand(1, &[index::SHOCK])
        .start();
    keep_mulligans(&mut e);
    reach_their_main_phase(&mut e, P1);

    let bear = on_battlefield(&e, P0, index::GRIZZLY_BEARS).unwrap();
    let tim = on_battlefield(&e, P1, index::PRODIGAL_SORCERER).unwrap();

    // Activated ability does NOT trigger Wild Defiance.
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
    assert_eq!(power_of(&e, bear), Some(2));
    assert_eq!(e.state().object(bear).unwrap().damage, 1);

    // Instant spell (Shock) DOES trigger Wild Defiance (+3/+3 -> 5/5), so Bear survives 3 total damage!
    cast_from_hand(&mut e, P1, index::SHOCK);
    aim_obj(&mut e, bear);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(e.state().object(bear).unwrap().zone, Zone::Battlefield);
    assert_eq!(power_of(&e, bear), Some(5));
}
