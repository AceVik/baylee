//! Whipkeeper, played: the damage a creature took this turn, once more.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("8c5a6c0e-53a3-4fc4-bb6e-c52f4d0e9490")
}

#[test]
fn the_target_is_dealt_what_it_has_taken() {
    let mut e = kit::game_now(
        SEED,
        &[card(), card()],
        &[index::COLOSSAL_DREADMAW, index::HILL_GIANT],
        &[index::LIGHTNING_BOLT, index::LIGHTNING_BOLT],
        &[],
    );
    let dreadmaw = kit::obj(&e, P1, index::COLOSSAL_DREADMAW);
    let giant = kit::obj(&e, P1, index::HILL_GIANT);
    pass_until(&mut e, |e| e.state().turn.active == P1);
    kit::next_main(&mut e, P0);
    kit::use_ability(&mut e, P0, card(), 0, &[giant], &[]);
    assert_eq!(kit::damage_on(&e, giant), 0, "it has been dealt none");
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    kit::cast_at(&mut e, P0, index::LIGHTNING_BOLT, &[dreadmaw], &[]);
    kit::use_ability(&mut e, P0, card(), 0, &[dreadmaw], &[]);
    assert_eq!(
        kit::zone_of(&e, dreadmaw),
        Zone::Graveyard,
        "three and three"
    );
    assert_eq!(kit::zone_of(&e, giant), Zone::Battlefield);
}
