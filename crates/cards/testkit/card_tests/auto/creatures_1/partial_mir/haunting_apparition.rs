use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};
use baylee_core::generated::index;

fn cast_choosing(
    engine: &mut Engine<RegistryLookup>,
    card: CardIndex,
    opponent: PlayerId,
) -> ObjectId {
    cast_with_floating(engine, kit::P0, card);
    pass_until(engine, |e| {
        matches!(e.pending(), Pending::ChoosePlayer { .. })
    });
    let Pending::ChoosePlayer { player, options } = engine.pending() else {
        unreachable!("waited for the entry choice");
    };
    assert_eq!(*player, kit::P0);
    assert_eq!(options.len(), 2);
    assert!(options.contains(&kit::P1) && options.contains(&kit::P2));
    engine
        .apply(kit::P0, PlayerAction::ChoosePlayer(opponent))
        .unwrap();
    kit::resolve_the_stack(engine, |_, _| None);
    let apparition = lk::obj(engine, kit::P0, card);
    assert_eq!(
        engine.state().object(apparition).unwrap().chosen_opponent(),
        Some(opponent)
    );
    apparition
}

#[test]
fn haunting_apparition_counts_only_green_creature_cards_in_the_chosen_opponents_graveyard() {
    let card = card_index("ced9130c-2865-49df-abdd-84069aa1b180");
    let (caster, other, chosen) = (kit::P0, kit::P1, kit::P2);
    let mut engine = Duel::table(SEED, forest(), 3)
        .battlefield(0, &[island(), swamp(), swamp(), swamp(), mountain()])
        .battlefield(1, &[island()])
        .battlefield(2, &[wild_elephant()])
        .hand(
            0,
            &[
                card,
                lightning_bolt(),
                index::CLING_TO_DUST,
                grizzly_bears(),
            ],
        )
        .hand(1, &[grizzly_bears(), unsummon()])
        .hand(
            2,
            &[
                grizzly_bears(),
                llanowar_elves(),
                gray_ogre(),
                giant_growth(),
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, caster);
    hand_to_graveyard(&mut engine, caster, grizzly_bears());
    hand_to_graveyard(&mut engine, other, grizzly_bears());
    let bear = hand_to_graveyard(&mut engine, chosen, grizzly_bears());
    hand_to_graveyard(&mut engine, chosen, llanowar_elves());
    hand_to_graveyard(&mut engine, chosen, gray_ogre());
    hand_to_graveyard(&mut engine, chosen, giant_growth());
    let elephant = lk::obj(&engine, chosen, wild_elephant());

    let blue = lk::obj(&engine, caster, island());
    let black = all_on_battlefield(&engine, caster, swamp());
    tap_mana_where(&mut engine, caster, |id| {
        id == blue || black[..2].contains(&id)
    });
    let apparition = cast_choosing(&mut engine, card, chosen);
    assert_eq!(pt(&engine, apparition), (3, 2));

    tap_all_mana_but(&mut engine, caster, Some(swamp()));
    cast_with_floating(&mut engine, caster, lightning_bolt());
    aim_at(&mut engine, caster, elephant);
    kit::resolve_the_stack(&mut engine, |_, _| None);
    assert_eq!(
        in_graveyard(&engine, chosen, wild_elephant()),
        Some(elephant)
    );
    assert_eq!(pt(&engine, apparition), (4, 2));

    cast_from_hand(&mut engine, caster, index::CLING_TO_DUST);
    aim_at(&mut engine, caster, bear);
    kit::resolve_the_stack(&mut engine, |_, _| None);
    assert_eq!(lk::zone_of(&engine, bear), Zone::Exile);
    assert_eq!(pt(&engine, apparition), (3, 2));

    engine.apply(caster, PlayerAction::PassPriority).unwrap();
    cast_from_hand(&mut engine, other, unsummon());
    aim_at(&mut engine, other, apparition);
    kit::resolve_the_stack(&mut engine, |_, _| None);
    assert_eq!(in_hand(&engine, caster, card), Some(apparition));
    assert_eq!(pt(&engine, apparition), (1, 2));

    kit::walk_to_next_own_main(&mut engine, caster);
    tap_all_mana(&mut engine, caster);
    let recast = cast_choosing(&mut engine, card, other);
    assert_eq!(pt(&engine, recast), (2, 2));
}
