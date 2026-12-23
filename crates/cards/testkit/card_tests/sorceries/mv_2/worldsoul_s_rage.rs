//! Worldsoul's Rage: X damage, and up to X lands out of two zones.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("3b6ef144-bb98-4686-9718-204f1c3cf020")
}

/// "Worldsoul's Rage deals X damage to any target. Put up to X land cards from
/// your hand and/or graveyard onto the battlefield tapped."
#[test]
fn it_burns_for_x_and_brings_up_to_x_lands_from_both_zones() {
    let lands = [index::ISLAND, index::SWAMP, index::MOUNTAIN];
    let hand = [card(), lands[0], lands[1], lands[2]];
    let mut e = kit::game_now(SEED, &[], &[], &hand, &[]);
    let ids = lands.map(|c| in_hand(&e, P0, c).unwrap());
    kit::into_graveyard(&mut e, P0, lands[1]);
    kit::float(&mut e, P0, &[(ManaColor::Red, 2), (ManaColor::Green, 2)]);
    kit::announce(&mut e, P0, card(), 0, 2, &[], &[P1]);
    let (_, offered) = kit::card_choice(&mut e);
    assert!(ids.iter().all(|l| offered.contains(l)), "{offered:?}");
    let Pending::ChooseCards { min, max, .. } = e.pending() else {
        unreachable!()
    };
    assert_eq!((*min, *max), (0, 2));
    kit::choose(&mut e, &ids[..2]);
    kit::settle(&mut e);
    assert_eq!(kit::life(&e, P1), 18);
    for land in &ids[..2] {
        assert_eq!(kit::zone_of(&e, *land), Zone::Battlefield);
        assert!(kit::tapped(&e, *land));
    }
    assert_eq!(kit::zone_of(&e, ids[2]), Zone::Hand);
}
