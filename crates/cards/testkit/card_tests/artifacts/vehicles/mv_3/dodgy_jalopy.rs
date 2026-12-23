//! Dodgy Jalopy — {2}{G} — Artifact — Vehicle (*/5)
//! As strong as your dearest creature, on the road and off it.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("469d820d-b7a6-414a-af18-71c1b1e42da5")
}

/// "Dodgy Jalopy's power is equal to the greatest mana value among creatures
/// you control."
#[test]
fn its_power_is_the_dearest_creature_of_yours() {
    let (giant, wurm) = (index::HILL_GIANT, index::CRAW_WURM);
    let board = [card(), giant];
    let mut e = kit::game_now(SEED, &board, &[wurm], &[], &[]);
    let [jalopy, pilot] = board.map(|c| kit::obj(&e, P0, c));
    assert_eq!(pt(&e, jalopy), (4, 5));
    activate(&mut e, P0, card(), 0);
    kit::choose(&mut e, &[pilot]);
    kit::settle(&mut e);
    assert!(types(&e, jalopy).contains(TypeSet::CREATURE));
    assert!(keywords(&e, jalopy).contains(KeywordSet::TRAMPLE));
    assert_eq!(pt(&e, jalopy), (4, 5), "it costs three itself");
}

/// "Scavenge {2}{G}": the counters are the power the card last had in the
/// graveyard, even if the dear creature is gone by the time it resolves.
#[test]
fn scavenged_it_leaves_the_power_it_had_in_the_graveyard() {
    let (bears, wurm) = (index::GRIZZLY_BEARS, index::CRAW_WURM);
    let board = [bears, wurm];
    let mut e = kit::game_now(SEED, &board, &[], &[card()], &[]);
    let [eater, dear] = board.map(|c| kit::obj(&e, P0, c));
    let jalopy = kit::into_graveyard(&mut e, P0, card());
    let mana = [(ManaColor::Green, 1), (ManaColor::Colorless, 2)];
    kit::float(&mut e, P0, &mana);
    e.apply(
        P0,
        PlayerAction::ActivateAbility {
            source: jalopy,
            ability_index: 1,
        },
    )
    .unwrap();
    kit::aim(&mut e, &[eater], &[]);
    assert_eq!(kit::zone_of(&e, jalopy), Zone::Exile);
    bury(&mut e, &[dear]);
    kit::settle(&mut e);
    assert_eq!(counters_on(&e, eater, CounterKind::P1P1), 6);
    assert_eq!(pt(&e, eater), (8, 8));
}
