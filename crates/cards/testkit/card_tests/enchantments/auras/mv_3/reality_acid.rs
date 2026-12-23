//! Reality Acid: when it goes, the enchanted permanent is sacrificed.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("232c297d-71b6-429f-99df-39a11dbcea40")
}

/// "When this Aura leaves the battlefield, enchanted permanent's controller
/// sacrifices it."
#[test]
fn after_three_upkeeps_the_enchanted_permanent_goes_with_it() {
    let (myr, bears) = (index::DARKSTEEL_MYR, index::GRIZZLY_BEARS);
    let mut e = kit::game_now(SEED, &[], &[myr, bears], &[card()], &[]);
    let (host, other) = (kit::obj(&e, P1, myr), kit::obj(&e, P1, bears));
    kit::float(&mut e, P0, &[(ManaColor::Blue, 3)]);
    kit::cast_at(&mut e, P0, card(), &[host], &[]);
    let acid = kit::obj(&e, P0, card());
    for left in [2, 1] {
        kit::next_main(&mut e, P0);
        assert_eq!(counters_on(&e, acid, CounterKind::Time), left);
        assert_eq!(kit::zone_of(&e, host), Zone::Battlefield);
    }
    kit::next_main(&mut e, P0);
    assert_eq!(kit::zone_of(&e, acid), Zone::Graveyard);
    assert_eq!(
        kit::zone_of(&e, host),
        Zone::Graveyard,
        "sacrificed, not destroyed"
    );
    assert_eq!(kit::zone_of(&e, other), Zone::Battlefield);
}
