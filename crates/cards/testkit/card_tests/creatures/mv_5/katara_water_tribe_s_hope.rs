//! Katara: a tide that lifts everybody as high as it is paid for.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

const KATARA: CardIndex = index::KATARA_WATER_TRIBE_S_HOPE;
const BEARS: CardIndex = index::GRIZZLY_BEARS;

/// "When Katara enters, create a 1/1 white Ally creature token." "Waterbend
/// {X}: Creatures you control have base power and toughness X/X until end of
/// turn": three is paid with one mana and the two others.
#[test]
fn the_whole_side_becomes_as_big_as_what_was_bent() {
    let mut e = kit::game_now(SEED, &[BEARS], &[BEARS], &[KATARA], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 4), (ManaColor::White, 1)]);
    kit::cast_at(&mut e, P0, KATARA, &[], &[]);
    let katara = kit::obj(&e, P0, KATARA);
    let mine = |e: &Engine<RegistryLookup>| {
        let state = e.state();
        let mut all = state.zones.list(ZoneLocation::Battlefield).to_vec();
        all.retain(|id| state.object(*id).is_some_and(|o| o.controller == P0));
        all
    };
    assert_eq!(mine(&e).len(), 3, "Bears, Katara and an Ally");
    kit::float(&mut e, P0, &[(ManaColor::Blue, 1)]);
    e.apply(
        P0,
        PlayerAction::ActivateAbility {
            source: katara,
            ability_index: 1,
        },
    )
    .unwrap();
    let helpers: Vec<_> = mine(&e).into_iter().filter(|id| *id != katara).collect();
    while !matches!(e.pending(), Pending::Priority { .. }) {
        match e.pending().clone() {
            Pending::ChooseNumber { min, .. } => {
                assert_eq!(min, 1, "X can't be 0");
                e.apply(P0, PlayerAction::ChooseNumber(3)).unwrap();
            }
            _ => kit::choose(&mut e, &helpers),
        }
    }
    kit::settle(&mut e);
    for id in mine(&e) {
        assert_eq!(pt(&e, id), (3, 3));
    }
    assert_eq!(pt(&e, kit::obj(&e, P1, BEARS)), (2, 2));
    pass_until(&mut e, |e| e.state().turn.active == P1);
    assert_eq!(pt(&e, kit::obj(&e, P0, BEARS)), (2, 2));
}

/// "Activate only during your turn."
#[test]
fn the_tide_waits_for_your_turn() {
    let mut e = kit::game_now(SEED, &[KATARA], &[], &[], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 2)]);
    assert!(kit::offered(&e, KATARA, P0, 1));
    pass_until(&mut e, |e| {
        e.state().turn.active == P1
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == P0)
    });
    kit::float(&mut e, P0, &[(ManaColor::Blue, 2)]);
    assert!(!kit::offered(&e, KATARA, P0, 1));
}
