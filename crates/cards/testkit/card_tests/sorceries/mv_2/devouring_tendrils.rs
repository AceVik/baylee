//! Devouring Tendrils, played: your creature bites, and the bitten one's death this turn is 2 life.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("c0112586-3826-452e-9e44-7e6edd197f78")
}

fn bite(mine: CardIndex, theirs: CardIndex) -> (Engine<RegistryLookup>, ObjectId) {
    let mut e = kit::game_now(SEED, &[mine], &[theirs], &[card()], &[]);
    let biter = kit::obj(&e, P0, mine);
    let bitten = kit::obj(&e, P1, theirs);
    kit::float(&mut e, P0, &[(ManaColor::Green, 2)]);
    cast_with_floating(&mut e, P0, card());
    for _ in 0..2 {
        let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
            panic!("a target, got {:?}", e.pending())
        };
        assert_eq!(options.len(), 1, "one creature of each side");
        kit::aim(&mut e, &options, &[]);
    }
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, biter), Zone::Battlefield);
    assert_eq!(kit::damage_on(&e, biter), 0, "a bite and no fight");
    (e, bitten)
}

#[test]
fn a_killed_creature_is_two_life() {
    let (e, bitten) = bite(index::HILL_GIANT, gray_ogre());
    assert_eq!(kit::zone_of(&e, bitten), Zone::Graveyard);
    assert_eq!(kit::life(&e, P0), 22);
    assert_eq!(kit::life(&e, P1), 20);
}

#[test]
fn it_may_die_later_in_the_turn_but_not_after_it() {
    let (mut e, bitten) = bite(gray_ogre(), index::HILL_GIANT);
    assert_eq!(kit::damage_on(&e, bitten), 2);
    assert_eq!(kit::life(&e, P0), 20);
    kill(&mut e, bitten);
    kit::settle(&mut e);
    assert_eq!(kit::life(&e, P0), 22, "it died this turn");

    let (mut e, bitten) = bite(gray_ogre(), index::HILL_GIANT);
    pass_until(&mut e, |e| e.state().turn.active == P1);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::Priority { .. }));
    kill(&mut e, bitten);
    kit::settle(&mut e);
    assert_eq!(kit::life(&e, P0), 20, "the turn is over");
}
