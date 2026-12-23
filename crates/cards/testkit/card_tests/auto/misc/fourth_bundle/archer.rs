//! Captain Jonathan Archer, a card of the fourth bundle no lane had played.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_core::generated::subtypes::creature;
use lk::{P0, P1};

/// Captain Jonathan Archer (TRK): "When Captain Archer enters, create Porthos,
/// a legendary 1/1 green Dog creature token." "Federation — {G}, {T}: Target
/// creature you control gets +X/+X until end of turn, where X is the number of
/// creature types among non-Borg creatures you control. Activate only as a
/// sorcery." Human, Officer, Dog and Giant are four; the Borg Noble counts for
/// nothing and neither do the creatures of the opponent.
#[test]
fn captain_archer_brings_porthos_and_counts_the_crew() {
    let archer = index::CAPTAIN_JONATHAN_ARCHER;
    let board = [index::HILL_GIANT, index::ONE_BORG_EVOLVED];
    let mut e = lk::game_now(SEED, &board, &[index::GRIZZLY_BEARS], &[archer], &[]);
    lk::float(
        &mut e,
        P0,
        &[(ManaColor::Green, 1), (ManaColor::Colorless, 2)],
    );
    lk::cast_at(&mut e, P0, archer, &[], &[]);
    let crew = tokens_of(&e, P0);
    assert_eq!(lk::token_names(&e, P0), ["Porthos"]);
    let dog = e.state().object(crew[0]).unwrap().characteristics();
    assert_eq!((dog.power, dog.toughness), (Some(1), Some(1)));
    assert!(dog.supertypes.contains(SupertypeSet::LEGENDARY));
    assert!(dog.subtypes.contains(creature::DOG));

    assert!(!lk::offered(&e, archer, P0, 1), "it came in this turn");
    lk::next_main(&mut e, P0);
    lk::float(&mut e, P0, &[(ManaColor::Green, 1)]);
    activate(&mut e, P0, archer, 1);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("a target is asked: {:?}", e.pending());
    };
    let bears = lk::obj(&e, P1, index::GRIZZLY_BEARS);
    assert!(!options.contains(&bears), "only a creature you control");
    lk::aim(&mut e, &[crew[0]], &[]);
    lk::settle(&mut e);
    let dog = e.state().object(crew[0]).unwrap().characteristics();
    assert_eq!((dog.power, dog.toughness), (Some(5), Some(5)));
    pass_until(&mut e, |e| e.state().turn.active == P1);
    let dog = e.state().object(crew[0]).unwrap().characteristics();
    assert_eq!((dog.power, dog.toughness), (Some(1), Some(1)));
}
