//! Push the Limit, played: the fleet comes back for a turn, crewless and fast.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("62e54c6d-d775-4597-bd4d-dc38460b33ec")
}

#[test]
fn mounts_and_vehicles_come_back_and_are_sacrificed_at_the_end_step() {
    let mut e = kit::game_now(
        SEED,
        &[index::SLEEK_SCHOONER, gray_ogre()],
        &[],
        &[
            card(),
            index::SLEEK_SCHOONER,
            index::DISTRICT_MASCOT,
            index::GRIZZLY_BEARS,
        ],
        &[],
    );
    let old = kit::obj(&e, P0, index::SLEEK_SCHOONER);
    let schooner = kit::into_graveyard(&mut e, P0, index::SLEEK_SCHOONER);
    let mascot = kit::into_graveyard(&mut e, P0, index::DISTRICT_MASCOT);
    let bears = kit::into_graveyard(&mut e, P0, index::GRIZZLY_BEARS);
    kit::float(&mut e, P0, &[(ManaColor::Red, 7)]);
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    assert_eq!(kit::zone_of(&e, bears), Zone::Graveyard);
    let haste = baylee_cards_dsl::KeywordSet::HASTE;
    for id in [old, schooner] {
        assert!(types(&e, id).contains(baylee_cards_dsl::TypeSet::CREATURE));
        assert_eq!(pt(&e, id), (4, 3));
        assert!(keywords(&e, id).contains(haste));
    }
    assert!(keywords(&e, mascot).contains(haste));
    kit::attack(&mut e, &[schooner, old]);
    kit::through_combat(&mut e);
    assert_eq!(kit::life(&e, P1), 12);
    pass_until(&mut e, |e| e.state().turn.active == P1);
    assert_eq!(
        [schooner, mascot].map(|id| kit::zone_of(&e, id)),
        [Zone::Graveyard; 2]
    );
    assert_eq!(
        kit::zone_of(&e, old),
        Zone::Battlefield,
        "it was not returned"
    );
}
