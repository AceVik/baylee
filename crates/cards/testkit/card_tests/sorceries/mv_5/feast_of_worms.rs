//! Feast of Worms: a legendary land takes another land of its controller with
//! it.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("905889fb-a123-4f7a-afc6-b4c6ccac9105")
}

/// "Destroy target land. If that land was legendary, its controller
/// sacrifices another land of their choice."
#[test]
fn a_legendary_land_costs_its_controller_another_land() {
    let (karakas, forest, bears) = (index::KARAKAS, index::FOREST, index::GRIZZLY_BEARS);
    let mut e = kit::game_now(
        SEED,
        &[forest],
        &[karakas, forest, forest, bears],
        &[card()],
        &[],
    );
    let target = kit::obj(&e, P1, karakas);
    let others = all_on_battlefield(&e, P1, forest);
    kit::float(&mut e, P0, &[(ManaColor::Green, 5)]);
    kit::announce(&mut e, P0, card(), 0, 0, &[target], &[]);
    let (asked, options) = kit::card_choice(&mut e);
    assert_eq!((asked, &options), (P1, &others));
    kit::choose(&mut e, &others[..1]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, target), Zone::Graveyard);
    assert_eq!(kit::zone_of(&e, others[0]), Zone::Graveyard);
    assert_eq!(kit::zone_of(&e, others[1]), Zone::Battlefield);
    assert!(on_battlefield(&e, P0, forest).is_some());
}

#[test]
fn an_ordinary_land_goes_alone() {
    let forest = index::FOREST;
    let mut e = kit::game_now(SEED, &[], &[forest, forest], &[card()], &[]);
    let lands = all_on_battlefield(&e, P1, forest);
    kit::float(&mut e, P0, &[(ManaColor::Green, 5)]);
    kit::cast_at(&mut e, P0, card(), &lands[..1], &[]);
    assert_eq!(all_on_battlefield(&e, P1, forest), lands[1..]);
}
