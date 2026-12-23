//! Korvold, Gleeful Glutton: cheaper after a varied sacrifice, and fed by a
//! varied graveyard.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::P0;

fn card() -> CardIndex {
    card_index("99e89098-bc55-4297-9407-ab9256b609da")
}

/// "This spell costs {1} less to cast for each card type among permanents
/// you've sacrificed this turn." One artifact creature is two types.
#[test]
fn an_artifact_creature_sacrificed_makes_it_two_cheaper() {
    let (memnite, reap) = (index::MEMNITE, index::ALTAR_S_REAP);
    let mut e = kit::game_now(SEED, &[memnite], &[], &[card(), reap], &[]);
    let fodder = kit::obj(&e, P0, memnite);
    kit::float(&mut e, P0, &[(ManaColor::Black, 2)]);
    cast_with_floating(&mut e, P0, reap);
    if matches!(e.pending(), Pending::ChooseCards { .. }) {
        kit::choose(&mut e, &[fodder]);
    }
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, fodder), Zone::Graveyard);
    let five = [
        (ManaColor::Black, 1),
        (ManaColor::Red, 1),
        (ManaColor::Green, 3),
    ];
    kit::float(&mut e, P0, &five);
    assert!(!kit::castable(&e, P0, card()), "six, not five");
    kit::float(&mut e, P0, &[(ManaColor::Green, 1)]);
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    kit::obj(&e, P0, card());
    assert_eq!(kit::pool_total(&e, P0), 0);
}

/// "Whenever Korvold deals combat damage to a player, put X +1/+1 counters on
/// Korvold and draw X cards, where X is the number of permanent types among
/// cards in your graveyard." An artifact creature, a land and an instant are
/// three: an instant is no permanent.
#[test]
fn it_grows_and_draws_by_the_permanent_types_in_your_graveyard() {
    let hand = [index::MEMNITE, index::FOREST, index::LIGHTNING_BOLT];
    let mut e = kit::game_now(SEED, &[card()], &[], &hand, &[]);
    for spent in hand {
        kit::into_graveyard(&mut e, P0, spent);
    }
    let (korvold, held) = (kit::obj(&e, P0, card()), kit::cards_in_hand(&e, P0));
    kit::attack(&mut e, &[korvold]);
    kit::through_combat(&mut e);
    assert_eq!(counters_on(&e, korvold, CounterKind::P1P1), 3);
    assert_eq!(pt(&e, korvold), (7, 7));
    assert_eq!(kit::cards_in_hand(&e, P0), held + 3);
}
