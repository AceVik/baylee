//! `cards/creatures/mv_4/dion_bahamut_s_dominant.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

/// Exiled and back as Bahamut, whose third chapter destroys and turns him
/// back into Dion.
#[test]
fn bahamut_grows_the_others_and_comes_back_as_dion() {
    let card = index::DION_BAHAMUT_S_DOMINANT;
    let mut e = kit::game_now(
        SEED,
        &[card, index::GRIZZLY_BEARS],
        &[index::HILL_GIANT],
        &[],
        &[],
    );
    let id = kit::obj(&e, P0, card);
    let bears = kit::obj(&e, P0, index::GRIZZLY_BEARS);
    let giant = kit::obj(&e, P1, index::HILL_GIANT);
    assert!(keywords(&e, id).contains(KeywordSet::FLYING), "your turn");
    kit::float(&mut e, P0, &[(ManaColor::White, 6)]);
    kit::use_ability(&mut e, P0, card, 2, &[], &[]);
    assert_eq!(pt(&e, id), (5, 5));
    assert_eq!(pt(&e, bears), (3, 3));
    assert!(keywords(&e, bears).contains(KeywordSet::FLYING));
    kit::next_main(&mut e, P0);
    assert_eq!(pt(&e, bears), (4, 4));
    pass_until(&mut e, |e| e.state().turn.active == P1);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    kit::aim(&mut e, &[giant], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, giant), Zone::Graveyard);
    assert_eq!(pt(&e, id), (3, 3), "Dion again");
    assert_eq!(tokens_of(&e, P0).len(), 1, "and his Knight");
}
