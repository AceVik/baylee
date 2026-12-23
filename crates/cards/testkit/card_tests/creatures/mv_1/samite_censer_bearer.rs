//! Samite Censer-Bearer: each of your creatures is spared one point of
//! damage.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("e980e565-2612-467e-aff1-e0a9ec1b80e9")
}

/// "{W}, Sacrifice this creature: Prevent the next 1 damage that would be
/// dealt to each creature you control this turn."
#[test]
fn each_of_your_creatures_is_spared_one_damage() {
    let (giant, bolt, shock) = (index::HILL_GIANT, index::LIGHTNING_BOLT, index::SHOCK);
    let mut e = kit::game_now(
        SEED,
        &[card(), giant, giant],
        &[giant],
        &[bolt, bolt, shock],
        &[],
    );
    let mine = all_on_battlefield(&e, P0, giant);
    let theirs = kit::obj(&e, P1, giant);
    kit::float(&mut e, P0, &[(ManaColor::White, 1)]);
    kit::use_ability(&mut e, P0, card(), 0, &[], &[]);
    assert!(in_graveyard(&e, P0, card()).is_some());
    kit::float(&mut e, P0, &[(ManaColor::Red, 3)]);
    kit::cast_at(&mut e, P0, bolt, &mine[..1], &[]);
    assert_eq!(kit::damage_on(&e, mine[0]), 2);
    kit::cast_at(&mut e, P0, shock, &mine[1..], &[]);
    assert_eq!(kit::damage_on(&e, mine[1]), 1, "a shield for each");
    kit::cast_at(&mut e, P0, bolt, &[theirs], &[]);
    assert_eq!(kit::zone_of(&e, theirs), Zone::Graveyard, "none for theirs");
}
