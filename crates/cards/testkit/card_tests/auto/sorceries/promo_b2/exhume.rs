//! Exhume (USG #134), played.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

/// "Each player puts a creature card from their graveyard onto the
/// battlefield": the caster chooses first (CR 101.4), and nothing enters
/// before the opponent has chosen as well.
#[test]
fn exhume_returns_a_creature_of_each_player_at_once() {
    let mut e = lk::game_now(
        SEED,
        &[],
        &[],
        &[index::EXHUME, gray_ogre(), sol_ring()],
        &[index::GRIZZLY_BEARS, index::HILL_GIANT],
    );
    let ogre = lk::into_graveyard(&mut e, lk::P0, gray_ogre());
    lk::into_graveyard(&mut e, lk::P0, sol_ring());
    let bears = lk::into_graveyard(&mut e, lk::P1, index::GRIZZLY_BEARS);
    let giant = lk::into_graveyard(&mut e, lk::P1, index::HILL_GIANT);
    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 2)]);
    cast_with_floating(&mut e, lk::P0, index::EXHUME);
    let (mut player, mut options) = lk::card_choice(&mut e);
    if player == lk::P0 {
        assert_eq!(options, [ogre], "a creature card, and not the Ring");
        lk::choose(&mut e, &[ogre]);
        (player, options) = lk::card_choice(&mut e);
    }
    assert_eq!(player, lk::P1);
    assert!(options.contains(&bears) && options.contains(&giant));
    assert_eq!(lk::zone_of(&e, ogre), Zone::Graveyard, "it waits");
    lk::choose(&mut e, &[giant]);
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, ogre), Zone::Battlefield);
    assert_eq!(on_battlefield(&e, lk::P1, index::HILL_GIANT), Some(giant));
    assert_eq!(lk::zone_of(&e, bears), Zone::Graveyard);
}
