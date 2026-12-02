//! `crates/cards/sets/2004/src/chk/kami_of_twisted_reflection.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn kami_of_twisted_reflection() -> CardIndex {
    card_index("f23bc7a3-325b-4b37-a4d8-19f3b260ca3d")
}

/// Kami of Twisted Reflection ({1}{U}{U} 2/2 Spirit):
/// "Sacrifice this creature: Return target creature you control to its owner's
/// hand."
#[test]
fn kami_of_twisted_reflection_sacrifices_to_bounce_your_creature_only() {
    let mut e = lk::game(
        SEED,
        &[kami_of_twisted_reflection(), index::GRIZZLY_BEARS],
        &[index::HILL_GIANT],
        &[],
        &[],
    );
    let kami = lk::obj(&e, lk::P0, kami_of_twisted_reflection());
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    let giant = lk::obj(&e, lk::P1, index::HILL_GIANT);

    activate(&mut e, lk::P0, kami_of_twisted_reflection(), 0);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert!(options.contains(&bears));
    assert!(
        !options.contains(&giant),
        "can target only a creature you control"
    );
    lk::aim(&mut e, &[bears], &[]);
    lk::settle(&mut e);

    assert_eq!(lk::zone_of(&e, kami), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, bears), Zone::Hand);
    assert_eq!(lk::zone_of(&e, giant), Zone::Battlefield);
}
