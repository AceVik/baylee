//! Azorius Herald: four life either way, but it stays only for blue mana.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("a0476da9-51b1-4cd3-90c4-ad01d0e4c3d6")
}

/// "This creature can't be blocked. When this creature enters, you gain 4
/// life. When this creature enters, sacrifice it unless {U} was spent to cast
/// it."
#[test]
fn only_blue_mana_keeps_it() {
    for (color, zone) in [
        (ManaColor::Blue, Zone::Battlefield),
        (ManaColor::White, Zone::Graveyard),
    ] {
        let mut e = kit::game_now(SEED, &[], &[], &[card()], &[]);
        let herald = in_hand(&e, P0, card()).unwrap();
        kit::float(&mut e, P0, &[(ManaColor::White, 2), (color, 1)]);
        kit::cast_at(&mut e, P0, card(), &[], &[]);
        assert_eq!(kit::zone_of(&e, herald), zone, "{color:?}");
        assert_eq!(kit::life(&e, P0), 24);
    }
}
