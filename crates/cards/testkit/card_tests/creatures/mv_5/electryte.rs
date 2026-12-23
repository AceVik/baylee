//! Electryte, played: unblocked, it burns everyone who blocked somebody else.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("5ff0c25f-4593-460b-9d7f-d9c37f135a18")
}

#[test]
fn its_power_hits_each_blocker_when_the_defending_player_was_hit() {
    let mut e = kit::game_now(
        SEED,
        &[card(), craw_wurm()],
        &[index::AEGIS_TURTLE, index::CENTAUR_COURSER],
        &[],
        &[],
    );
    let [electryte, wurm] = [card(), craw_wurm()].map(|c| kit::obj(&e, P0, c));
    let [turtle, courser] =
        [index::AEGIS_TURTLE, index::CENTAUR_COURSER].map(|c| kit::obj(&e, P1, c));
    kit::attack(&mut e, &[electryte, wurm]);
    kit::block(&mut e, &[(turtle, wurm)]);
    pass_until(&mut e, |e| kit::life(e, P1) < 20 && stack_is_empty(e));
    assert_eq!(kit::life(&e, P1), 17);
    assert_eq!(kit::zone_of(&e, turtle), Zone::Graveyard, "six and three");
    assert_eq!(kit::damage_on(&e, courser), 0, "it did not block");
}
