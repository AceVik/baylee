//! `cards/artifacts/equipment/mv_4/helm_of_the_host.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_core::preset::RULES_REVISION;

/// Helm of the Host copies Grizzly Bears, and Cackling Counterpart copies the
/// token: whether the first token and the second one have haste, at the rules
/// of `revision`.
fn haste_of_the_token_and_its_copy(revision: u16) -> [bool; 2] {
    let mut e = lk::game_at(
        revision,
        SEED,
        &[index::HELM_OF_THE_HOST, index::GRIZZLY_BEARS],
        &[],
        &[index::CACKLING_COUNTERPART],
        &[],
    );
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 5)]);
    lk::use_ability(&mut e, lk::P0, index::HELM_OF_THE_HOST, 1, &[bears], &[]);
    pass_until(&mut e, |e| tokens_of(e, lk::P0).len() == 1);
    let token = tokens_of(&e, lk::P0)[0];

    pass_until(
        &mut e,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == lk::P0),
    );
    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 3)]);
    cast_with_floating(&mut e, lk::P0, index::CACKLING_COUNTERPART);
    lk::aim(&mut e, &[token], &[]);
    pass_until(&mut e, |e| tokens_of(e, lk::P0).len() == 2);
    let tokens = tokens_of(&e, lk::P0);
    let copy = tokens.into_iter().find(|id| *id != token).unwrap();
    [token, copy].map(|id| keywords(&e, id).contains(KeywordSet::HASTE))
}

/// "Create a token that's a copy of equipped creature, except the token isn't
/// legendary. That token gains haste.": the haste is no exception of the copy,
/// so what copies the token has none. Below rules revision 6 it was one (CR
/// 707.9a).
#[test]
fn helm_of_the_host_gives_haste_to_its_token_and_not_to_a_copy_of_it() {
    assert_eq!(
        haste_of_the_token_and_its_copy(RULES_REVISION),
        [true, false]
    );
    assert_eq!(haste_of_the_token_and_its_copy(5), [true, true]);
}
