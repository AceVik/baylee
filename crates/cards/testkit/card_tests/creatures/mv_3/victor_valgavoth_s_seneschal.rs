//! `victor_valgavoth_s_seneschal.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// The first, second and third enchantment of a turn do three different
/// things, the last with a creature card out of any graveyard.
#[test]
fn three_enchantments_climb_the_ladder() {
    let victor = card_index("92bf8f05-cbfd-42d8-8bc1-d7f2e46f9872");
    let anthem = index::GLORIOUS_ANTHEM;
    let mut e = lk::game_now(
        SEED,
        &[victor],
        &[],
        &[anthem, anthem, anthem, anthem],
        &[index::GRIZZLY_BEARS, index::SHIVAN_DRAGON],
    );
    let dragon = lk::into_graveyard(&mut e, P1, index::SHIVAN_DRAGON);
    let bears = in_hand(&e, P1, index::GRIZZLY_BEARS).unwrap();
    lk::float(&mut e, P0, &[(ManaColor::White, 12)]);
    lk::cast_until_asked(&mut e, P0, anthem);
    assert!(matches!(e.pending(), Pending::Arrange { .. }), "surveil 2");
    let Pending::Arrange { player, .. } = e.pending().clone() else {
        unreachable!()
    };
    let top = lk::top_of(&e, P0, 2);
    e.apply(player, look_answer(&top, &[])).unwrap();
    lk::settle(&mut e);
    lk::cast_until_asked(&mut e, P0, anthem);
    assert_eq!(lk::card_choice(&mut e).0, P1);
    lk::choose(&mut e, &[bears]);
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, bears), Zone::Graveyard);
    lk::cast_until_asked(&mut e, P0, anthem);
    lk::choose(&mut e, &[dragon]);
    lk::settle(&mut e);
    assert_eq!(on_battlefield(&e, P0, index::SHIVAN_DRAGON), Some(dragon));
    lk::cast_until_asked(&mut e, P0, anthem);
    assert!(
        matches!(e.pending(), Pending::Priority { .. }),
        "no fourth step"
    );
}
