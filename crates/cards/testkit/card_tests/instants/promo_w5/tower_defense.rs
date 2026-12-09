//! `sets/2013/src/gtc/tower_defense.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn tower_defense() -> CardIndex {
    card_index("58853200-efbe-41cc-87f1-720841308f4d")
}

/// Tower Defense (`58853200-efbe-41cc-87f1-720841308f4d`) — {1}{G} Instant:
/// "Creatures you control get +0/+5 and gain reach until end of turn."
#[test]
fn tower_defense_grants_toughness_and_reach_so_ground_creature_blocks_flyer() {
    let mut e = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS],
        &[index::SERRA_ANGEL],
        &[tower_defense()],
        &[],
    );
    let bears = lk::obj(&e, P0, index::GRIZZLY_BEARS);
    let angel = lk::obj(&e, P1, index::SERRA_ANGEL);

    // On P1's main phase, P1 passes priority so P0 can cast Tower Defense before combat.
    reach_their_main_phase(&mut e, P1);
    lk::pass_once(&mut e);
    lk::float(&mut e, P0, &[(ManaColor::Green, 2)]);
    lk::cast_at(&mut e, P0, tower_defense(), &[], &[]);

    let c = e.state().object(bears).unwrap().characteristics();
    assert_eq!((c.power, c.toughness), (Some(2), Some(7)));
    assert!(c.keywords.contains(KeywordSet::REACH));

    let offer = lk::attack(&mut e, &[angel]);
    assert!(
        lk::may_block(&offer, bears, angel),
        "reach lets Bears block Serra Angel"
    );
    lk::block(&mut e, &[(bears, angel)]);
    lk::through_combat(&mut e);

    assert_eq!(
        lk::zone_of(&e, bears),
        Zone::Battlefield,
        "2/7 Bears survives 4 damage"
    );
    assert_eq!(lk::damage_on(&e, bears), 4);
    assert_eq!(lk::life(&e, P0), 20);
}
