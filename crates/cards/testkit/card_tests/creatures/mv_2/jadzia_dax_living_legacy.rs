use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn jadzia() -> CardIndex {
    card_index("67601646-f906-4824-9269-3cf89766d25f")
}

#[test]
fn only_your_first_main_places_a_counter_then_counts_all_kinds_for_green() {
    let mut e = kit::game_now(SEED, &[jadzia()], &[], &[], &[]);
    let source = kit::obj(&e, P0, jadzia());
    assert!(!stack_is_empty(&e));
    assert_eq!(kit::pool_total(&e, P0), 0);
    assert_eq!(counters_on(&e, source, CounterKind::P1P1), 0);
    kit::settle(&mut e);
    assert_eq!(counters_on(&e, source, CounterKind::P1P1), 1);
    assert_eq!(kit::pool_of(&e, P0, ManaColor::Green), 1);

    kit::through_combat(&mut e);
    assert!(stack_is_empty(&e));
    assert_eq!(kit::pool_total(&e, P0), 0);
    pass_until(&mut e, |e| {
        e.state().turn.active == P1 && e.state().turn.phase == Phase::FirstMain
    });
    assert!(stack_is_empty(&e));
    assert_eq!(counters_on(&e, source, CounterKind::P1P1), 1);
    pass_until(&mut e, |e| {
        e.state().turn.active == P0 && e.state().turn.phase == Phase::FirstMain
    });
    // Two other counters arrive before the second trigger resolves.
    e.dev_state_mut(P0)
        .unwrap()
        .object_mut(source)
        .unwrap()
        .counters
        .set(CounterKind::Charge, 2);
    kit::settle(&mut e);
    assert_eq!(counters_on(&e, source, CounterKind::P1P1), 2);
    assert_eq!(kit::pool_of(&e, P0, ManaColor::Green), 4);
    assert_eq!(kit::pool_total(&e, P1), 0);
}

#[test]
fn counts_the_counters_actually_placed_and_cannot_transfer_from_play() {
    let mut e = kit::game_now(SEED, &[jadzia(), index::DOUBLING_SEASON], &[], &[], &[]);
    let source = kit::obj(&e, P0, jadzia());
    kit::settle(&mut e);
    assert_eq!(counters_on(&e, source, CounterKind::P1P1), 2);
    assert_eq!(kit::pool_of(&e, P0, ManaColor::Green), 2);
    kit::float(&mut e, P0, &[(ManaColor::Green, 1)]);
    assert!(!kit::offered(&e, jadzia(), P0, 1));
}

#[test]
fn blink_in_response_uses_last_known_counters_and_leaves_the_new_jadzia_alone() {
    let mut e = kit::game_now(SEED, &[jadzia()], &[], &[ephemerate()], &[]);
    let source = kit::obj(&e, P0, jadzia());
    e.dev_state_mut(P0)
        .unwrap()
        .object_mut(source)
        .unwrap()
        .counters
        .set(CounterKind::P1P1, 3);
    kit::float(&mut e, P0, &[(ManaColor::White, 1)]);
    kit::cast_at(&mut e, P0, ephemerate(), &[source], &[]);
    let returned = kit::obj(&e, P0, jadzia());
    assert_eq!(counters_on(&e, returned, CounterKind::P1P1), 0);
    assert_eq!(kit::pool_of(&e, P0, ManaColor::Green), 3);
}

#[test]
fn transfer_symbiont_discards_from_hand_as_a_cost_and_can_target_either_side() {
    for seat in [P0, P1] {
        let bears = index::GRIZZLY_BEARS;
        let mut e = kit::game_now(SEED, &[bears, index::ISLAND], &[bears], &[jadzia()], &[]);
        let source = in_hand(&e, P0, jadzia()).unwrap();
        let target = kit::obj(&e, seat, bears);
        kit::float(&mut e, P0, &[(ManaColor::Colorless, 2)]);
        assert!(!kit::offered(&e, jadzia(), P0, 1));
        kit::float(&mut e, P0, &[(ManaColor::Green, 1)]);
        assert!(kit::offered(&e, jadzia(), P0, 1));
        e.apply(
            P0,
            PlayerAction::ActivateAbility {
                source,
                ability_index: 1,
            },
        )
        .unwrap();
        let options = pass_until_targets(&mut e, P0);
        assert!(options.contains(&target));
        assert!(!options.contains(&kit::obj(&e, P0, index::ISLAND)));
        kit::aim(&mut e, &[target], &[]);
        assert_eq!(kit::zone_of(&e, source), Zone::Graveyard);
        assert_eq!(kit::pool_total(&e, P0), 0);
        assert_eq!(counters_on(&e, target, CounterKind::P1P1), 0);
        kit::settle(&mut e);
        assert_eq!(counters_on(&e, target, CounterKind::P1P1), 2);
        assert_eq!(power_of(&e, target), Some(4));
    }
}
