#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};
use baylee_core::color::{Color, ColorSet};
use baylee_core::generated::{index, subtypes};
use baylee_engine::turn::Step;

fn activate_for(
    engine: &mut Engine<RegistryLookup>,
    dead: ObjectId,
    corpse: ObjectId,
    expected: &[ObjectId],
) {
    kit::activate_object(engine, lk::P0, dead, 0);
    let Pending::ChooseCards {
        options,
        min: 1,
        max: 1,
        ..
    } = engine.pending()
    else {
        panic!("expected a choice of one creature card for the exile cost");
    };
    assert_eq!(options.len(), expected.len());
    assert!(expected.iter().all(|card| options.contains(card)));
    engine
        .apply(
            lk::P0,
            PlayerAction::ChooseObjects {
                objects: vec![corpse],
            },
        )
        .unwrap();
    assert_eq!(lk::zone_of(engine, corpse), Zone::Exile);
}

#[test]
fn balduvian_dead_sacrifices_each_hasty_token_at_its_own_next_end_step() {
    let dead_card = card_index("18d6b89a-3588-43d9-a247-4747a7d784fc");
    let mut engine = lk::game(
        SEED,
        &[
            dead_card,
            mountain(),
            mountain(),
            swamp(),
            swamp(),
            swamp(),
            swamp(),
        ],
        &[],
        &[grizzly_bears(), llanowar_elves(), lightning_bolt()],
        &[],
    );
    let dead = lk::obj(&engine, lk::P0, dead_card);
    let bears = hand_to_graveyard(&mut engine, lk::P0, grizzly_bears());
    let elves = hand_to_graveyard(&mut engine, lk::P0, llanowar_elves());
    hand_to_graveyard(&mut engine, lk::P0, lightning_bolt());
    let swamps = all_on_battlefield(&engine, lk::P0, swamp());
    let first_payment = [lk::obj(&engine, lk::P0, mountain()), swamps[0], swamps[1]];
    assert_eq!(
        tap_mana_where(&mut engine, lk::P0, |id| first_payment.contains(&id)),
        3
    );
    activate_for(&mut engine, dead, bears, &[bears, elves]);
    kit::resolve_the_stack(&mut engine, |_, _| None);
    let first = tokens_of(&engine, lk::P0)[0];
    assert_eq!(pt(&engine, first), (3, 1));
    let characteristics = engine.state().object(first).unwrap().characteristics();
    assert_eq!(
        characteristics.colors,
        ColorSet::from_slice(&[Color::Black, Color::Red])
    );
    assert!(
        characteristics
            .subtypes
            .contains(subtypes::creature::GRAVEBORN)
    );
    lk::attack(&mut engine, &[first]);
    lk::block(&mut engine, &[]);
    lk::through_combat(&mut engine);
    assert_eq!(lk::life(&engine, lk::P1), 17);

    lk::to_step(&mut engine, lk::P0, Step::End);
    assert!(!stack_is_empty(&engine));
    tap_all_mana(&mut engine, lk::P0);
    activate_for(&mut engine, dead, elves, &[elves]);
    kit::resolve_the_stack(&mut engine, |_, _| None);
    let survivors = tokens_of(&engine, lk::P0);
    assert_eq!(survivors.len(), 1);
    assert_ne!(survivors[0], first);

    lk::to_step(&mut engine, lk::P1, Step::End);
    kit::resolve_the_stack(&mut engine, |_, _| None);
    assert!(tokens_of(&engine, lk::P0).is_empty());
}

#[test]
fn balduvian_dead_cannot_sacrifice_its_token_after_an_opponent_takes_control() {
    let dead_card = card_index("18d6b89a-3588-43d9-a247-4747a7d784fc");
    let mut engine = lk::game(
        SEED,
        &[dead_card, mountain(), mountain(), mountain()],
        &[island(), island(), island(), island()],
        &[grizzly_bears()],
        &[index::CONTROL_MAGIC],
    );
    let dead = lk::obj(&engine, lk::P0, dead_card);
    let corpse = hand_to_graveyard(&mut engine, lk::P0, grizzly_bears());
    reach_their_main_phase(&mut engine, lk::P1);
    pass_until(&mut engine, |e| at_rest(e, lk::P0));
    tap_all_mana(&mut engine, lk::P0);
    activate_for(&mut engine, dead, corpse, &[corpse]);
    pass_until(&mut engine, |e| at_rest(e, lk::P1));

    let token = tokens_of(&engine, lk::P0)[0];
    cast_from_hand(&mut engine, lk::P1, index::CONTROL_MAGIC);
    aim_at(&mut engine, lk::P1, token);
    pass_until(&mut engine, |e| at_rest(e, lk::P1));
    assert_eq!(tokens_of(&engine, lk::P1), vec![token]);

    lk::to_step(&mut engine, lk::P1, Step::End);
    assert!(!stack_is_empty(&engine));
    kit::resolve_the_stack(&mut engine, |_, _| None);
    assert_eq!(tokens_of(&engine, lk::P1), vec![token]);
}

#[test]
fn balduvian_dead_still_pays_when_its_ability_is_countered() {
    let dead_card = card_index("18d6b89a-3588-43d9-a247-4747a7d784fc");
    let mut engine = lk::game(
        SEED,
        &[dead_card, mountain(), mountain(), mountain()],
        &[island()],
        &[grizzly_bears()],
        &[index::STIFLE],
    );
    let dead = lk::obj(&engine, lk::P0, dead_card);
    let corpse = hand_to_graveyard(&mut engine, lk::P0, grizzly_bears());
    tap_all_mana(&mut engine, lk::P0);
    activate_for(&mut engine, dead, corpse, &[corpse]);
    let ability = *engine
        .state()
        .zones
        .list(ZoneLocation::Stack)
        .last()
        .unwrap();
    engine.apply(lk::P0, PlayerAction::PassPriority).unwrap();
    cast_from_hand(&mut engine, lk::P1, index::STIFLE);
    aim_at(&mut engine, lk::P1, ability);
    kit::resolve_the_stack(&mut engine, |_, _| None);

    assert_eq!(lk::zone_of(&engine, corpse), Zone::Exile);
    assert_eq!(lk::pool_total(&engine, lk::P0), 0);
    assert!(tokens_of(&engine, lk::P0).is_empty());
}
