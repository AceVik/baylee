//! Kitsune Palliator: everyone and every creature is spared one point of
//! damage.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("ed854708-5a65-4293-bebc-d7c639407ba5")
}

/// "{T}: Prevent the next 1 damage that would be dealt to each creature and
/// each player this turn."
#[test]
fn each_creature_and_each_player_is_spared_one_damage() {
    let (giant, bolt) = (index::HILL_GIANT, index::LIGHTNING_BOLT);
    let mut e = kit::game_now(SEED, &[card(), giant], &[giant], &[bolt; 5], &[]);
    let giants = [kit::obj(&e, P0, giant), kit::obj(&e, P1, giant)];
    kit::use_ability(&mut e, P0, card(), 0, &[], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Red, 5)]);
    for id in giants {
        kit::cast_at(&mut e, P0, bolt, &[id], &[]);
        assert_eq!(kit::damage_on(&e, id), 2);
    }
    for (seat, life) in [(P0, 18), (P1, 18), (P1, 15)] {
        kit::cast_at(&mut e, P0, bolt, &[], &[seat]);
        assert_eq!(kit::life(&e, seat), life, "one shield each");
    }
}
