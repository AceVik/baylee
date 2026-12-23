//! Gandalf, Goblins' Bane // Flameshape (HOB), played.

use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, zones2_kit as kit};
use baylee_core::generated::index;
use baylee_engine::choice::CastModeKind;

const GANDALF: CardIndex = index::GANDALF_GOBLINS_BANE;

/// "Whenever you cast a noncreature spell, Gandalf gets +1/+1 until end of turn
/// and deals 1 damage to each opponent."
#[test]
fn gandalf_answers_a_noncreature_spell() {
    let hand = [index::GRIZZLY_BEARS, index::DIVINATION];
    let mut e = kit::table_now(SEED, &[(&[GANDALF], &hand), (&[], &[]), (&[], &[])]);
    let gandalf = lk::obj(&e, lk::P0, GANDALF);
    let lives = |e: &Engine<RegistryLookup>| {
        [lk::P0, lk::P1, PlayerId::new(2)].map(|seat| lk::life(e, seat))
    };
    let [mine, first, second] = lives(&e);
    kit::cast_rich(&mut e, lk::P0, index::GRIZZLY_BEARS);
    lk::settle(&mut e);
    assert_eq!(
        (pt(&e, gandalf), lives(&e)),
        ((2, 3), [mine, first, second])
    );
    kit::cast_rich(&mut e, lk::P0, index::DIVINATION);
    lk::settle(&mut e);
    assert_eq!(pt(&e, gandalf), (3, 4));
    assert_eq!(lives(&e), [mine, first - 1, second - 1]);
    pass_until(&mut e, |e| e.state().turn.active == lk::P1);
    assert_eq!(pt(&e, gandalf), (2, 3));
}

/// "Look at the top two cards of your library and exile them face down. For as
/// long as they remain exiled, you may play them if you control a Wizard." He is
/// one himself, cast from his adventure.
#[test]
fn flameshape_waits_for_a_wizard() {
    let hand = [GANDALF, index::GRIZZLY_BEARS];
    let mut e = kit::table_now(SEED, &[(&[], &hand), (&[], &[])]);
    let bears = lk::put_on_top(&mut e, lk::P0, index::GRIZZLY_BEARS);
    let top = lk::top_of(&e, lk::P0, 3);
    kit::only_mana(&mut e, lk::P0, &[(ManaColor::Red, 2)]);
    cast_with_floating(&mut e, lk::P0, GANDALF);
    if let Pending::ChooseCastMode { options, .. } = e.pending().clone() {
        let adventure = options
            .iter()
            .position(|option| matches!(option.kind, CastModeKind::Face(1)))
            .expect("the adventure");
        e.apply(lk::P0, PlayerAction::ChooseMode(adventure))
            .expect("two mana");
    }
    kit::onward(&mut e, stack_is_empty);
    assert!(kit::hidden(&e, bears) && kit::hidden(&e, top[1]));
    assert_eq!(lk::zone_of(&e, top[2]), Zone::Library);
    let offers = |e: &mut Engine<RegistryLookup>, seat| {
        kit::only_mana(e, seat, &[(ManaColor::Green, 2)]);
        [bears, top[1]].map(|id| kit::playable(e, seat, id))
    };
    assert_eq!(offers(&mut e, lk::P0), [false; 2], "no Wizard");

    let gandalf = e
        .state()
        .zones
        .list(ZoneLocation::Exile(lk::P0))
        .iter()
        .copied()
        .find(|id| ![bears, top[1]].contains(id))
        .expect("on an adventure");
    kit::only_mana(&mut e, lk::P0, &[(ManaColor::Red, 3)]);
    e.apply(lk::P0, PlayerAction::CastSpell { card: gandalf })
        .expect("cast from exile");
    lk::settle(&mut e);
    assert_eq!(offers(&mut e, lk::P0), [true; 2]);
    lk::next_main(&mut e, lk::P1);
    assert_eq!(offers(&mut e, lk::P1), [false; 2]);
    lk::next_main(&mut e, lk::P0);
    assert_eq!(
        offers(&mut e, lk::P0),
        [true; 2],
        "as long as they are exiled"
    );

    // Without a Wizard no longer, and again with the next one.
    let state = e.dev_state_mut(lk::P0).expect("the harness may set up");
    state
        .move_object(
            gandalf,
            ZoneLocation::Hand(lk::P0),
            baylee_engine::zone::ZonePosition::Top,
            baylee_engine::event::Cause::Effect,
        )
        .expect("he leaves");
    e.refresh_offer();
    assert_eq!(offers(&mut e, lk::P0), [false; 2]);
}
