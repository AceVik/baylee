//! Sephiroth: cells that make every carrier his equal.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

const SEPHIROTH: CardIndex = index::SEPHIROTH_FALLEN_HERO;
const BEARS: CardIndex = index::GRIZZLY_BEARS;
const LIONS: CardIndex = index::SAVANNAH_LIONS;

/// "You may put a cell counter on target creature. Until end of turn, each
/// modified creature you control has base power and toughness 7/5": the Lions
/// carry the cell, the Bears a +1/+1 counter that counts on top, and
/// Sephiroth himself nothing.
#[test]
fn whoever_carries_a_counter_has_his_strength_for_the_turn() {
    for cell in [true, false] {
        let mut e = kit::game_now(SEED, &[SEPHIROTH, BEARS, LIONS], &[], &[], &[]);
        let sephiroth = kit::obj(&e, P0, SEPHIROTH);
        let (bears, lions) = (kit::obj(&e, P0, BEARS), kit::obj(&e, P0, LIONS));
        kit::set_counters(&mut e, bears, CounterKind::P1P1, 1);
        kit::attackers_offered(&mut e);
        e.apply(
            P0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(sephiroth, Defender::Player(P1))],
            },
        )
        .unwrap();
        pass_until_targets(&mut e, P0);
        kit::aim(&mut e, &[lions], &[]);
        kit::until_asked(&mut e);
        kit::yes_no(&mut e, cell);
        kit::settle(&mut e);
        assert_eq!(pt(&e, lions), if cell { (7, 5) } else { (2, 1) });
        assert_eq!(pt(&e, bears), (8, 6));
        pass_until(&mut e, |e| e.state().turn.active == P1);
        assert_eq!((pt(&e, lions), pt(&e, bears)), ((2, 1), (3, 3)));
        assert_eq!(kit::life(&e, P1), 13);
    }
}

/// "{3}, Sacrifice a modified creature: Return this card from your graveyard
/// to the battlefield tapped."
#[test]
fn a_modified_creature_brings_him_back() {
    let mut e = kit::game_now(SEED, &[BEARS, LIONS], &[], &[SEPHIROTH], &[]);
    let sephiroth = kit::into_graveyard(&mut e, P0, SEPHIROTH);
    let bears = kit::obj(&e, P0, BEARS);
    kit::float(&mut e, P0, &[(ManaColor::Red, 3)]);
    assert!(!may_return(&e, sephiroth), "nothing is modified");
    kit::set_counters(&mut e, bears, CounterKind::Charge, 1);
    e.refresh_offer();
    assert!(may_return(&e, sephiroth));
    e.apply(
        P0,
        PlayerAction::ActivateAbility {
            source: sephiroth,
            ability_index: 1,
        },
    )
    .unwrap();
    if matches!(e.pending(), Pending::ChooseCards { .. }) {
        assert_eq!(kit::card_choice(&mut e).1, vec![bears]);
        kit::choose(&mut e, &[bears]);
    }
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, bears), Zone::Graveyard);
    let back = kit::obj(&e, P0, SEPHIROTH);
    assert!(kit::tapped(&e, back));
}

fn may_return(e: &Engine<RegistryLookup>, sephiroth: ObjectId) -> bool {
    let Pending::Priority { legal, .. } = e.pending() else {
        panic!("priority expected, got {:?}", e.pending());
    };
    legal.abilities.contains(&(sephiroth, 1))
}
