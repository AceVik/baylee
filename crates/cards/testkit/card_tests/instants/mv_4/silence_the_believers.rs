//! `cards/instants/mv_4/silence_the_believers.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

/// Two targets cost {2}{B} more than one, and the Aura on one of them is
/// exiled with it while an Aura elsewhere stays.
#[test]
fn both_creatures_and_the_aura_on_one_go_and_strive_is_paid() {
    let silence = index::SILENCE_THE_BELIEVERS;
    let aura = index::HOLY_STRENGTH;
    let mut e = kit::game_now(
        SEED,
        &[index::GRIZZLY_BEARS],
        &[index::HILL_GIANT, index::LLANOWAR_ELVES],
        &[silence, aura, aura],
        &[],
    );
    let bears = kit::obj(&e, P0, index::GRIZZLY_BEARS);
    let giant = kit::obj(&e, P1, index::HILL_GIANT);
    let elves = kit::obj(&e, P1, index::LLANOWAR_ELVES);
    let mut worn = Vec::new();
    for host in [giant, bears] {
        kit::float(&mut e, P0, &[(ManaColor::White, 1)]);
        let card = in_hand(&e, P0, aura).unwrap();
        kit::cast_at(&mut e, P0, aura, &[host], &[]);
        worn.push(card);
    }
    kit::float(&mut e, P0, &[(ManaColor::Black, 7)]);
    kit::cast_at(&mut e, P0, silence, &[giant, elves], &[]);
    assert_eq!(kit::pool_total(&e, P0), 0, "4 and 3 more for the second");
    for id in [giant, elves, worn[0]] {
        assert_eq!(kit::zone_of(&e, id), Zone::Exile);
    }
    for id in [bears, worn[1]] {
        assert_eq!(kit::zone_of(&e, id), Zone::Battlefield);
    }
}
