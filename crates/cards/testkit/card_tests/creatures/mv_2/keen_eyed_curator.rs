//! Keen-Eyed Curator: four card types among the cards it exiled.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("46ce3698-e4e6-44e9-8b99-2b12a703e91e")
}

/// "As long as there are four or more card types among cards exiled with this
/// creature, it gets +4/+4 and has trample." and "{1}: Exile target card from
/// a graveyard."
#[test]
fn the_fourth_card_type_wakes_it() {
    let types = [
        index::GRIZZLY_BEARS,
        index::LIGHTNING_BOLT,
        index::BONESPLITTER,
        index::FOREST,
    ];
    let mut e = kit::game_now(SEED, &[card()], &[], &types[..3], &types[3..]);
    let curator = kit::obj(&e, P0, card());
    let mut buried: Vec<ObjectId> = types[..3]
        .iter()
        .map(|c| kit::into_graveyard(&mut e, P0, *c))
        .collect();
    buried.push(kit::into_graveyard(&mut e, P1, types[3]));
    for (n, id) in buried.iter().enumerate() {
        assert_eq!(pt(&e, curator), (3, 3), "{n} card types");
        kit::float(&mut e, P0, &[(ManaColor::Colorless, 1)]);
        kit::use_ability(&mut e, P0, card(), 2, &[*id], &[]);
        assert_eq!(kit::zone_of(&e, *id), Zone::Exile);
    }
    assert_eq!(pt(&e, curator), (7, 7));
    let chars = e.state().object(curator).unwrap().characteristics();
    assert!(chars.keywords.contains(KeywordSet::TRAMPLE));
}
