//! `cards/creatures/mv_5/corpse_harvester.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn corpse_harvester() -> CardIndex {
    card_index("f02ad6fa-7a82-471a-979e-0bb9ba866ef6")
}

/// "{1}{B}, {T}, Sacrifice a creature: Search your library for a Zombie card
/// and a Swamp card, reveal them, put them into your hand, then shuffle." The
/// Ogre is sacrificed; the first question offers the Zombie and not the Swamp
/// or the Giant, the second the Swamp alone, and both come to the hand.
#[test]
fn corpse_harvester_finds_a_zombie_and_a_swamp() {
    let mut e = lk::game_now(
        SEED,
        &[corpse_harvester(), gray_ogre()],
        &[],
        &[index::SCATHE_ZOMBIES, index::SWAMP, index::HILL_GIANT],
        &[],
    );
    let [zombies, swamp, giant] = [index::SCATHE_ZOMBIES, index::SWAMP, index::HILL_GIANT]
        .map(|card| lk::put_on_top(&mut e, lk::P0, card));
    let harvester = lk::obj(&e, lk::P0, corpse_harvester());
    let ogre = lk::obj(&e, lk::P0, gray_ogre());
    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 2)]);
    activate(&mut e, lk::P0, corpse_harvester(), 0);
    let Pending::ChooseCards { options, .. } = e.pending().clone() else {
        panic!("the sacrifice is asked, got {:?}", e.pending());
    };
    assert!(options.contains(&ogre) && options.contains(&harvester));
    let answer = |e: &mut Engine<RegistryLookup>, pick: ObjectId| {
        e.apply(
            lk::P0,
            PlayerAction::ChooseObjects {
                objects: vec![pick],
            },
        )
        .unwrap();
    };
    answer(&mut e, ogre);
    for (found, others) in [(zombies, [swamp, giant]), (swamp, [zombies, giant])] {
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseCards { .. })
        });
        let Pending::ChooseCards { options, .. } = e.pending().clone() else {
            unreachable!()
        };
        assert!(options.contains(&found));
        assert!(others.iter().all(|other| !options.contains(other)));
        answer(&mut e, found);
    }
    lk::settle(&mut e);
    assert!(lk::tapped(&e, harvester));
    assert_eq!(lk::zone_of(&e, ogre), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, zombies), Zone::Hand);
    assert_eq!(lk::zone_of(&e, swamp), Zone::Hand);
    assert_eq!(lk::zone_of(&e, giant), Zone::Library);
}

/// Below rules revision 6 the card was a stub.
#[test]
fn corpse_harvester_had_no_ability_below_revision_6() {
    assert!(lk::offers_no_ability_at(5, corpse_harvester()));
}
