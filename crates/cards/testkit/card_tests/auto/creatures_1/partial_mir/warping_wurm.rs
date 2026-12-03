use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};
use baylee_core::generated::index;
use baylee_engine::choice::default_arrangement;
use baylee_engine::turn::Step;

fn phased_out(engine: &Engine<RegistryLookup>, wurm: ObjectId) -> bool {
    engine
        .state()
        .object(wurm)
        .unwrap()
        .status
        .contains(Status::PHASED_OUT)
}

#[test]
fn warping_wurm_gets_a_counter_when_it_phases_in_at_untap() {
    let wurm_card = card_index("c54c1517-cf7c-4afb-92f8-70c9d1591b45");
    let mut engine = lk::game(
        SEED,
        &[forest(), forest(), island(), island()],
        &[],
        &[wurm_card],
        &[],
    );
    cast_from_hand(&mut engine, lk::P0, wurm_card);
    kit::resolve_the_stack(&mut engine, |_, _| None);
    let wurm = lk::obj(&engine, lk::P0, wurm_card);
    assert_eq!(counters_on(&engine, wurm, CounterKind::P1P1), 0);

    reach_their_main_phase(&mut engine, lk::P1);
    reach_their_main_phase(&mut engine, lk::P0);
    assert!(phased_out(&engine, wurm));
    assert_eq!(counters_on(&engine, wurm, CounterKind::P1P1), 0);
    reach_their_main_phase(&mut engine, lk::P1);

    kit::drive(
        &mut engine,
        |e| {
            e.state().turn.active == lk::P0
                && e.state().turn.step == Step::Upkeep
                && matches!(e.pending(), Pending::Priority { player, .. } if *player == lk::P0)
        },
        |_, pending| match pending {
            Pending::Arrange {
                cards,
                piles,
                prompt: ArrangePrompt::TriggerOrder,
                ..
            } => Some(PlayerAction::Arrange {
                piles: default_arrangement(cards, piles).unwrap(),
            }),
            _ => None,
        },
    );
    assert!(!phased_out(&engine, wurm));
    tap_all_mana(&mut engine, lk::P0);
    kit::resolve_the_stack(&mut engine, |_, pending| {
        matches!(
            pending,
            Pending::YesNo {
                prompt: YesNoPrompt::PayMana { .. },
                ..
            }
        )
        .then_some(PlayerAction::YesNo(true))
    });
    assert!(!phased_out(&engine, wurm));
    assert_eq!(counters_on(&engine, wurm, CounterKind::P1P1), 1);
}

#[test]
fn warping_wurm_gets_a_counter_when_an_effect_phases_it_in() {
    let wurm_card = card_index("c54c1517-cf7c-4afb-92f8-70c9d1591b45");
    let mut engine = lk::game(
        SEED,
        &[
            forest(),
            forest(),
            island(),
            island(),
            swamp(),
            swamp(),
            swamp(),
            plains(),
            plains(),
        ],
        &[],
        &[wurm_card, index::OUBLIETTE, index::DISENCHANT],
        &[],
    );
    let mut green_blue = all_on_battlefield(&engine, lk::P0, forest());
    green_blue.extend(all_on_battlefield(&engine, lk::P0, island()));
    tap_mana_where(&mut engine, lk::P0, |id| green_blue.contains(&id));
    cast_with_floating(&mut engine, lk::P0, wurm_card);
    kit::resolve_the_stack(&mut engine, |_, _| None);
    let wurm = lk::obj(&engine, lk::P0, wurm_card);

    tap_all_mana_but(&mut engine, lk::P0, Some(plains()));
    cast_with_floating(&mut engine, lk::P0, index::OUBLIETTE);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    aim_at(&mut engine, lk::P0, wurm);
    kit::resolve_the_stack(&mut engine, |_, _| None);
    assert!(phased_out(&engine, wurm));
    assert_eq!(counters_on(&engine, wurm, CounterKind::P1P1), 0);

    let oubliette = lk::obj(&engine, lk::P0, index::OUBLIETTE);
    cast_from_hand(&mut engine, lk::P0, index::DISENCHANT);
    aim_at(&mut engine, lk::P0, oubliette);
    kit::resolve_the_stack(&mut engine, |_, _| None);
    assert!(!phased_out(&engine, wurm));
    assert!(is_tapped(&engine, wurm));
    assert_eq!(counters_on(&engine, wurm, CounterKind::P1P1), 1);
}
