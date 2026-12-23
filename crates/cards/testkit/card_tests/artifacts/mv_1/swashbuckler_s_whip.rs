//! `cards/artifacts/mv_1/swashbuckler_s_whip.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

#[test]
fn the_wearer_taps_and_discovers() {
    let card = index::SWASHBUCKLER_S_WHIP;
    let bears = index::GRIZZLY_BEARS;
    let mut e = kit::game_now(SEED, &[card, bears], &[index::HILL_GIANT], &[], &[]);
    let wearer = kit::obj(&e, P0, bears);
    let giant = kit::obj(&e, P1, index::HILL_GIANT);
    kit::float(&mut e, P0, &[(ManaColor::Red, 3)]);
    kit::use_ability(&mut e, P0, card, 0, &[wearer], &[]);
    assert!(keywords(&e, wearer).contains(KeywordSet::REACH));
    let Pending::Priority { legal, .. } = e.pending().clone() else {
        unreachable!()
    };
    let (source, ability_index) = *legal
        .abilities
        .iter()
        .find(|(id, _)| *id == wearer)
        .expect("the granted tap ability");
    e.apply(
        P0,
        PlayerAction::ActivateAbility {
            source,
            ability_index,
        },
    )
    .unwrap();
    kit::aim(&mut e, &[giant], &[]);
    kit::settle(&mut e);
    assert!(is_tapped(&e, giant) && is_tapped(&e, wearer));
}
