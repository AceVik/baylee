//! Commander's Plate: +3/+3 and protection from the colors outside the
//! identity of its controller's commander, and from none without one.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("cae166de-e681-40a0-83a8-3c17cf40e2fc")
}

/// Player 0's game, with Isamaru (white) as their commander or without one,
/// the Plate on Grizzly Bears.
fn armed(commanders: &[CardIndex]) -> (Engine<RegistryLookup>, ObjectId) {
    let mut e = Duel::new(SEED, index::FOREST)
        .battlefield(0, &[card(), index::GRIZZLY_BEARS])
        .hand(
            0,
            &[
                index::UNSUMMON,
                index::GIANT_GROWTH,
                index::TERROR,
                index::SWORDS_TO_PLOWSHARES,
            ],
        )
        .commander(0, commanders)
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, P0);
    let bears = kit::obj(&e, P0, index::GRIZZLY_BEARS);
    kit::float(&mut e, P0, &[(ManaColor::Colorless, 5)]);
    kit::use_ability(&mut e, P0, card(), 3, &[bears], &[]);
    assert_eq!(pt(&e, bears), (5, 5));
    kit::float(
        &mut e,
        P0,
        &[
            (ManaColor::Blue, 1),
            (ManaColor::Green, 1),
            (ManaColor::Black, 2),
            (ManaColor::White, 1),
        ],
    );
    (e, bears)
}

#[test]
fn every_color_outside_the_identity_is_protected_from() {
    let (e, _) = armed(&[index::ISAMARU_HOUND_OF_KONDA]);
    for spell in [index::UNSUMMON, index::GIANT_GROWTH, index::TERROR] {
        assert!(!kit::castable(&e, P0, spell), "{spell:?}");
    }
    assert!(
        kit::castable(&e, P0, index::SWORDS_TO_PLOWSHARES),
        "white is in it"
    );
}

/// CR 903.4f: without a commander the quality is undefined.
#[test]
fn without_a_commander_it_protects_from_nothing() {
    let (e, _) = armed(&[]);
    for spell in [index::UNSUMMON, index::GIANT_GROWTH, index::TERROR] {
        assert!(kit::castable(&e, P0, spell), "{spell:?}");
    }
}

/// "Equip commander {3}" may only aim at the commander on the battlefield.
#[test]
fn the_cheap_equip_is_for_the_commander() {
    let (mut e, _) = armed(&[index::ISAMARU_HOUND_OF_KONDA]);
    kit::float(&mut e, P0, &[(ManaColor::Colorless, 3)]);
    assert!(
        !kit::offered(&e, card(), P0, 2),
        "it is in the command zone"
    );
    let commander = e.state().commanders[0][0].object;
    e.dev_state_mut(P0)
        .unwrap()
        .move_object(
            commander,
            baylee_engine::zone::ZoneLocation::Battlefield,
            baylee_engine::zone::ZonePosition::Top,
            baylee_engine::event::Cause::Setup,
        )
        .unwrap();
    e.refresh_offer();
    let commander = e.state().commanders[0][0].object;
    activate(&mut e, P0, card(), 2);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("a target is owed, got {:?}", e.pending());
    };
    assert_eq!(options.as_slice(), &[commander]);
    kit::aim(&mut e, &[commander], &[]);
    kit::settle(&mut e);
    assert_eq!(pt(&e, commander), (5, 5));
}
