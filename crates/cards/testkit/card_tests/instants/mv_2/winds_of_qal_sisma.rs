//! Winds of Qal Sisma: a fog, and with a great creature a fog for one side.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("e7871b4d-a408-4377-beee-6b1d3c7dd57d")
}

/// P0's `mine` attacks, P1's Hill Giant blocks it and P0 casts the Winds;
/// whether the Giant lives, and the damage on P0's creature.
fn fought(mine: CardIndex) -> (bool, u16) {
    let giant = index::HILL_GIANT;
    let mut e = kit::game_now(SEED, &[mine], &[giant], &[card()], &[]);
    let (mine, giant) = (kit::obj(&e, P0, mine), kit::obj(&e, P1, giant));
    kit::attack(&mut e, &[mine]);
    kit::block(&mut e, &[(giant, mine)]);
    kit::float(&mut e, P0, &[(ManaColor::Green, 2)]);
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    kit::through_combat(&mut e);
    (
        kit::zone_of(&e, giant) == Zone::Battlefield,
        kit::damage_on(&e, mine),
    )
}

#[test]
fn with_power_four_only_their_creatures_deal_none() {
    assert_eq!(fought(index::HILL_GIANT), (true, 0), "nobody is hurt");
    assert_eq!(fought(index::AIR_ELEMENTAL), (false, 0), "ferocious");
}
