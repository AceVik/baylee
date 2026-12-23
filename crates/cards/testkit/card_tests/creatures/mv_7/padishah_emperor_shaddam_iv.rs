//! `cards/creatures/mv_7/padishah_emperor_shaddam_iv.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

#[test]
fn the_monarch_pays_a_life_for_a_treasure_and_the_greatest_power_dies() {
    let card = index::PADISHAH_EMPEROR_SHADDAM_IV;
    let mut e = kit::game_now(
        SEED,
        &[index::GRIZZLY_BEARS],
        &[index::HILL_GIANT, index::SHIVAN_DRAGON],
        &[card, index::LIGHTNING_BOLT],
        &[],
    );
    let bears = kit::obj(&e, P0, index::GRIZZLY_BEARS);
    let giant = kit::obj(&e, P1, index::HILL_GIANT);
    let dragon = kit::obj(&e, P1, index::SHIVAN_DRAGON);
    kit::float(&mut e, P0, &[(ManaColor::Black, 7), (ManaColor::Red, 1)]);
    cast_with_floating(&mut e, P0, card);
    kit::settle(&mut e);
    assert_eq!(e.state().monarch, Some(P0));
    let life = kit::life(&e, P0);
    cast_with_floating(&mut e, P0, index::LIGHTNING_BOLT);
    kit::aim(&mut e, &[bears], &[]);
    kit::resolve_with(&mut e, &[]);
    assert_eq!(kit::life(&e, P0), life - 1);
    assert_eq!(tokens_of(&e, P0).len(), 1, "a Treasure");
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. }) || e.state().turn.active == P1
    });
    if let Pending::ChooseTargets { options, .. } = e.pending().clone() {
        assert_eq!(options, vec![dragon]);
        kit::aim(&mut e, &[dragon], &[]);
        kit::resolve_with(&mut e, &[]);
    }
    pass_until(&mut e, |e| e.state().turn.active == P1);
    assert_eq!(kit::zone_of(&e, dragon), Zone::Graveyard);
    assert_eq!(kit::zone_of(&e, giant), Zone::Battlefield);
}
