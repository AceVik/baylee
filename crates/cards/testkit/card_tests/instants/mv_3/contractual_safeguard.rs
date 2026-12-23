//! Contractual Safeguard, played in and out of its controller's main phase.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_card_testkit::card_tests::seats_kit::counter_kind;
use baylee_cards_dsl::CounterKind;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("8ac43884-9f03-4945-98ea-c744d0403f32")
}

fn board() -> (Engine<RegistryLookup>, [ObjectId; 4]) {
    let mut e = kit::game_now(
        SEED,
        &[gray_ogre(), index::GRIZZLY_BEARS, index::HILL_GIANT],
        &[serra_angel()],
        &[card()],
        &[],
    );
    let ids = [
        kit::obj(&e, P0, gray_ogre()),
        kit::obj(&e, P0, index::GRIZZLY_BEARS),
        kit::obj(&e, P0, index::HILL_GIANT),
        kit::obj(&e, P1, serra_angel()),
    ];
    (e, ids)
}

#[test]
fn in_your_main_phase_the_shield_counter_may_be_the_kind_that_is_passed_on() {
    let (mut e, [ogre, bears, giant, angel]) = board();
    kit::float(&mut e, P0, &[(ManaColor::White, 3)]);
    cast_with_floating(&mut e, P0, card());
    let (player, options) = kit::card_choice(&mut e);
    assert_eq!(player, P0);
    assert_eq!(options.len(), 3, "a creature you control: {options:?}");
    assert!(!options.contains(&angel));
    kit::choose(&mut e, &[ogre]);
    kit::settle(&mut e);
    for id in [ogre, bears, giant] {
        assert_eq!(
            counters_on(&e, id, CounterKind::Shield),
            1,
            "the ogre gets no second one"
        );
    }
    assert_eq!(counters_on(&e, angel, CounterKind::Shield), 0);
}

#[test]
fn the_creature_and_then_its_kind_are_chosen() {
    let (mut e, [ogre, bears, giant, angel]) = board();
    kit::set_counters(&mut e, bears, CounterKind::P1P1, 3);
    kit::set_counters(&mut e, bears, CounterKind::Flying, 1);
    kit::set_counters(&mut e, angel, CounterKind::Stun, 1);
    kit::float(&mut e, P0, &[(ManaColor::White, 3)]);
    cast_with_floating(&mut e, P0, card());
    kit::card_choice(&mut e);
    kit::choose(&mut e, &[giant]);
    let (_, options) = kit::card_choice(&mut e);
    assert_eq!(
        options.len(),
        2,
        "the giant with its shield, the bears: {options:?}"
    );
    kit::choose(&mut e, &[bears]);
    let offered = counter_kind(&mut e, P0, CounterKind::P1P1);
    assert_eq!(offered.len(), 2, "{offered:?}");
    kit::settle(&mut e);
    assert_eq!(
        counters_on(&e, bears, CounterKind::P1P1),
        3,
        "each other creature"
    );
    assert_eq!(
        counters_on(&e, ogre, CounterKind::P1P1),
        1,
        "one, not three"
    );
    assert_eq!(counters_on(&e, giant, CounterKind::P1P1), 1);
    assert_eq!(counters_on(&e, ogre, CounterKind::Flying), 0);
}

#[test]
fn in_another_turn_there_is_no_shield_counter() {
    let (mut e, [ogre, bears, giant, _]) = board();
    kit::set_counters(&mut e, ogre, CounterKind::Reach, 1);
    pass_until(&mut e, |e| {
        e.state().turn.active == P1
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == P0)
    });
    kit::float(&mut e, P0, &[(ManaColor::White, 3)]);
    cast_with_floating(&mut e, P0, card());
    kit::settle(&mut e);
    assert_eq!(counters_on(&e, ogre, CounterKind::Shield), 0);
    for id in [ogre, bears, giant] {
        assert_eq!(counters_on(&e, id, CounterKind::Reach), 1);
    }
}
