//! Balduvian Dead — `{3}{B}` 2/3 Creature — Zombie (Masters Edition II)
//!
//! `{2}{R}`, Exile a creature card from your graveyard: Create a 3/1 black and red Graveborn
//! creature token with haste. Sacrifice it at the beginning of the next end step.
//!
//! The token is sacrificed by the ability's controller only while they control it (CR 701.21a).
//! These tests play rules revision 1; the last plays the Partial body revision 0 keeps.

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
    let mut engine = lk::game_now(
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

    // The second token was made after this end step began, so the next end
    // step is the opponent's: it lives through their turn until then.
    reach_their_main_phase(&mut engine, lk::P1);
    assert_eq!(tokens_of(&engine, lk::P0), survivors);
    lk::to_step(&mut engine, lk::P1, Step::End);
    assert!(!stack_is_empty(&engine));
    kit::resolve_the_stack(&mut engine, |_, _| None);
    assert!(tokens_of(&engine, lk::P0).is_empty());
}

#[test]
fn balduvian_dead_cannot_sacrifice_its_token_after_an_opponent_takes_control() {
    let dead_card = card_index("18d6b89a-3588-43d9-a247-4747a7d784fc");
    let mut engine = lk::game_now(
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
    let mut engine = lk::game_now(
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

/// `COMPAT(rules_revision 1)`: below it the card is its Partial body, as
/// every record from before the revision was played: the token ability is
/// off the card.
#[test]
fn below_revision_1_balduvian_dead_is_a_two_three_without_the_token_ability() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, swamp())
        .at_revision(0)
        .battlefield(
            0,
            &[
                swamp(),
                swamp(),
                swamp(),
                swamp(),
                mountain(),
                mountain(),
                mountain(),
            ],
        )
        .hand(
            0,
            &[
                card_index("18d6b89a-3588-43d9-a247-4747a7d784fc"),
                grizzly_bears(),
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let corpse = in_hand(&engine, p0, grizzly_bears()).unwrap();
    engine
        .dev_state_mut(p0)
        .unwrap()
        .move_object(
            corpse,
            ZoneLocation::Graveyard(p0),
            baylee_engine::zone::ZonePosition::Top,
            baylee_engine::event::Cause::Effect,
        )
        .unwrap();
    engine.refresh_offer();

    cast_from_hand(
        &mut engine,
        p0,
        card_index("18d6b89a-3588-43d9-a247-4747a7d784fc"),
    );
    pass_until(&mut engine, stack_is_empty);
    let dead = on_battlefield(
        &engine,
        p0,
        card_index("18d6b89a-3588-43d9-a247-4747a7d784fc"),
    )
    .expect("Balduvian Dead enters");
    assert_eq!(pt(&engine, dead), (2, 3));

    // {2}{R} and a creature card in the graveyard are both there, and the ability is not: a Graveborn
    // that nothing sacrifices at the end step would stay for good.
    tap_all_mana(&mut engine, p0);
    assert!(
        engine
            .apply(
                p0,
                PlayerAction::ActivateAbility {
                    source: dead,
                    ability_index: 0,
                },
            )
            .is_err(),
        "the token ability is not on the card"
    );
    assert!(tokens_of(&engine, p0).is_empty());
    assert_eq!(
        engine.state().object(corpse).unwrap().zone,
        Zone::Graveyard,
        "nothing was exiled"
    );
}
