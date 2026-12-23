//! Canopy Gargantuan, played into its controller's next upkeep.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_cards_dsl::CounterKind;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("ec1e69b1-f664-494b-8da2-c7199872b08b")
}

#[test]
fn every_other_creature_of_yours_grows_by_its_own_toughness() {
    let mut e = kit::game_now(
        SEED,
        &[card(), index::HILL_GIANT, index::GRIZZLY_BEARS],
        &[serra_angel()],
        &[],
        &[],
    );
    let gargantuan = kit::obj(&e, P0, card());
    let giant = kit::obj(&e, P0, index::HILL_GIANT);
    let bears = kit::obj(&e, P0, index::GRIZZLY_BEARS);
    let angel = kit::obj(&e, P1, serra_angel());
    kit::set_counters(&mut e, bears, CounterKind::P1P1, 1);
    pass_until(&mut e, |e| e.state().turn.active == P1);
    assert_eq!(pt(&e, giant), (3, 3), "not in player 1's upkeep");
    kit::next_main(&mut e, P0);
    assert_eq!(pt(&e, giant), (6, 6), "three counters for toughness 3");
    assert_eq!(
        pt(&e, bears),
        (6, 6),
        "toughness 3 with its counter: three more"
    );
    assert_eq!(pt(&e, gargantuan), (7, 7), "each other creature");
    assert_eq!(pt(&e, angel), (4, 4));
}

#[test]
fn an_opponent_pays_two_to_aim_at_it() {
    let mut e = kit::game_now(SEED, &[index::MURDER], &[card()], &[index::MURDER], &[]);
    let gargantuan = kit::obj(&e, P1, card());
    kit::float(&mut e, P0, &[(ManaColor::Black, 3)]);
    kit::cast_at(&mut e, P0, index::MURDER, &[gargantuan], &[]);
    assert_eq!(
        kit::zone_of(&e, gargantuan),
        Zone::Battlefield,
        "ward was not paid"
    );
}
