//! Show and Tell (USG #96), played.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

/// "Each player may put an artifact, creature, enchantment, or land card from
/// their hand onto the battlefield." Both enter together: Clone may copy the
/// Ogre that is there and not the Giant that enters with it (CR 614.12).
#[test]
fn show_and_tell_puts_both_cards_in_together() {
    let mut e = lk::game_now(
        SEED,
        &[],
        &[gray_ogre()],
        &[index::SHOW_AND_TELL, index::CLONE, index::LIGHTNING_BOLT],
        &[index::HILL_GIANT],
    );
    let ogre = lk::obj(&e, lk::P1, gray_ogre());
    let clone = in_hand(&e, lk::P0, index::CLONE).unwrap();
    let giant = in_hand(&e, lk::P1, index::HILL_GIANT).unwrap();
    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 3)]);
    cast_with_floating(&mut e, lk::P0, index::SHOW_AND_TELL);
    assert_eq!(
        lk::card_choice(&mut e),
        (lk::P0, vec![clone]),
        "a permanent card, and not the Bolt"
    );
    lk::choose(&mut e, &[clone]);
    assert_eq!(lk::card_choice(&mut e), (lk::P1, vec![giant]));
    lk::choose(&mut e, &[giant]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets {
        player, options, ..
    } = e.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!((player, options), (lk::P0, vec![ogre]));
    lk::aim(&mut e, &[ogre], &[]);
    lk::settle(&mut e);
    assert_eq!(pt(&e, clone), (2, 2), "a Gray Ogre");
    assert_eq!(lk::zone_of(&e, giant), Zone::Battlefield);
}
