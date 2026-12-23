//! Oblivion Sower: four cards go, and any land that player has lost may come
//! to its caster.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("d39b9f64-dc9b-413f-8d05-e21ef46d6756")
}
use baylee_card_testkit::card_tests::{aura_kit as ak, partials_w1b_kit as wk};

/// The lands on offer are all that player owns in exile, the one from before
/// among them; those chosen come under your control, before the Sower does.
#[test]
fn every_land_they_own_in_exile_is_on_offer() {
    let (bears, giant) = (index::GRIZZLY_BEARS, index::HILL_GIANT);
    let top = [mountain(), bears, forest(), giant, plains()];
    let theirs = [&[island()], &top[..]].concat();
    let mut e = kit::game_now(SEED, &[], &[], &[card()], &theirs);
    let old = hand_to(&mut e, P1, island(), ZoneLocation::Exile(P1));
    let library = wk::replace_library(&mut e, P1, &top);
    kit::float(&mut e, P0, &[(ManaColor::Colorless, 6)]);
    cast_with_floating(&mut e, P0, card());
    kit::aim_player(&mut e, P1);
    let (chooser, mut offer) = kit::card_choice(&mut e);
    offer.sort_unstable();
    let mut lands = vec![old, library[0], library[2]];
    lands.sort_unstable();
    assert_eq!((chooser, offer), (P0, lands));
    assert!(on_battlefield(&e, P0, card()).is_none(), "still a spell");
    kit::choose(&mut e, &[old, library[2]]);
    kit::settle(&mut e);
    for land in [old, library[2]] {
        assert_eq!(kit::zone_of(&e, land), Zone::Battlefield);
        assert_eq!(ak::controller_of(&e, land), P0);
    }
    assert_eq!(kit::zone_of(&e, library[0]), Zone::Exile, "any number");
    assert_eq!(kit::zone_of(&e, library[1]), Zone::Exile);
    assert_eq!(kit::zone_of(&e, library[4]), Zone::Library, "four cards");
    assert!(on_battlefield(&e, P0, card()).is_some());
}
