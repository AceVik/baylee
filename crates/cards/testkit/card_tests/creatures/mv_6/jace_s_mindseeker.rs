//! `jace_s_mindseeker.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// "An instant or sorcery spell from among them" asks about the spell: the
/// Giant's Stomp is one. Below rules revision 10 the card had to be one.
#[test]
fn an_adventure_is_a_spell_among_them() {
    let seeker = index::JACE_S_MINDSEEKER;
    let giant = index::BONECRUSHER_GIANT;
    for (revision, at) in [(9, Zone::Graveyard), (10, Zone::Exile)] {
        let mut e = lk::game_at(revision, SEED, &[], &[], &[seeker], &[giant]);
        let card = lk::put_on_top(&mut e, P1, giant);
        lk::float(&mut e, P0, &[(ManaColor::Blue, 6)]);
        cast_with_floating(&mut e, P0, seeker);
        lk::resolve_with(&mut e, &[card]);
        assert_eq!(lk::zone_of(&e, card), at, "revision {revision}");
    }
}
