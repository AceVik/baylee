//! `crates/cards/sets/2004/src/chk/kodama_of_the_south_tree.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn kodama_of_the_south_tree() -> CardIndex {
    card_index("655ff78d-3e77-4c97-a1e2-bd6a3c65cd77")
}

/// Kodama of the South Tree ({2}{G}{G} 4/4 Legendary Spirit):
/// "Whenever you cast a Spirit or Arcane spell, each other creature you
/// control gets +1/+1 and gains trample until end of turn."
#[test]
fn kodama_of_the_south_tree_pumps_and_gives_trample_to_other_creatures_you_control() {
    let mut e = lk::game(
        SEED,
        &[kodama_of_the_south_tree(), index::GRIZZLY_BEARS],
        &[index::SCATHE_ZOMBIES, index::MERFOLK_OF_THE_PEARL_TRIDENT],
        &[index::REACH_THROUGH_MISTS, index::LANTERN_KAMI],
        &[],
    );
    let kodama = lk::obj(&e, lk::P0, kodama_of_the_south_tree());
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    let zombies = lk::obj(&e, lk::P1, index::SCATHE_ZOMBIES);
    let merfolk = lk::obj(&e, lk::P1, index::MERFOLK_OF_THE_PEARL_TRIDENT);

    // Cast Arcane spell: other creature you control gets +1/+1 and Trample.
    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 1)]);
    lk::cast_at(&mut e, lk::P0, index::REACH_THROUGH_MISTS, &[], &[]);
    assert_eq!(pt(&e, bears), (3, 3));
    assert!(keywords(&e, bears).contains(KeywordSet::TRAMPLE));
    assert_eq!(pt(&e, kodama), (4, 4), "Kodama does not pump itself");
    assert!(!keywords(&e, kodama).contains(KeywordSet::TRAMPLE));
    assert_eq!(pt(&e, zombies), (2, 2), "opponent's creatures unaffected");

    // Cast Spirit spell: triggers again -> Bears becomes 4/4 Trample.
    lk::float(&mut e, lk::P0, &[(ManaColor::White, 1)]);
    lk::cast_at(&mut e, lk::P0, index::LANTERN_KAMI, &[], &[]);
    assert_eq!(pt(&e, bears), (4, 4));
    assert_eq!(pt(&e, kodama), (4, 4));

    // Verify granted Trample in combat: 4/4 Bears blocked by 1/1 Merfolk deals 3 excess damage.
    let offer = lk::attack(&mut e, &[bears]);
    assert!(lk::may_block(&offer, merfolk, bears));
    lk::block(&mut e, &[(merfolk, bears)]);
    lk::through_combat(&mut e);
    assert_eq!(lk::zone_of(&e, merfolk), Zone::Graveyard);
    assert_eq!(lk::life(&e, lk::P1), 17);

    // Pump and Trample expire at end of turn.
    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(pt(&e, bears), (2, 2));
    assert!(!keywords(&e, bears).contains(KeywordSet::TRAMPLE));
}
