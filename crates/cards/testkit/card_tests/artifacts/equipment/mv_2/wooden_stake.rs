//! Wooden Stake: a Vampire that meets the equipped creature in combat is
//! destroyed.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("1b26dbb7-0ae5-4279-87b6-1b722c30a386")
}

/// "Equipped creature gets +1/+0. Whenever equipped creature blocks or becomes
/// blocked by a Vampire, destroy that creature. It can't be regenerated."
#[test]
fn a_vampire_that_blocks_the_bearer_is_destroyed_and_a_giant_is_not() {
    let (bears, vampire, giant) = (
        index::GRIZZLY_BEARS,
        index::SENGIR_VAMPIRE,
        index::HILL_GIANT,
    );
    let mut e = kit::game_now(SEED, &[card(), bears], &[vampire, giant], &[], &[]);
    let bearer = kit::obj(&e, P0, bears);
    let (sengir, other) = (kit::obj(&e, P1, vampire), kit::obj(&e, P1, giant));
    kit::float(&mut e, P0, &[(ManaColor::White, 1)]);
    kit::use_ability(&mut e, P0, card(), 2, &[bearer], &[]);
    assert_eq!(pt(&e, bearer), (3, 2));
    kit::attack(&mut e, &[bearer]);
    kit::block(&mut e, &[(sengir, bearer), (other, bearer)]);
    kit::settle(&mut e);
    assert_eq!(
        kit::zone_of(&e, sengir),
        Zone::Graveyard,
        "before any damage"
    );
    assert_eq!(kit::zone_of(&e, bearer), Zone::Battlefield);
    assert_eq!(kit::zone_of(&e, other), Zone::Battlefield, "no Vampire");
}
