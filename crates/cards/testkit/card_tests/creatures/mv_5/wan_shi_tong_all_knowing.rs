//! `wan_shi_tong_all_knowing.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// The owner puts the permanent second from the top, and a card that goes
/// into a library makes two Spirits. A token that leaves is not a card.
#[test]
fn a_card_put_into_a_library_makes_two_spirits() {
    let owl = card_index("6927bd2e-cb05-487a-af86-89ede6e8dabd");
    let mut e = lk::game_now(SEED, &[], &[index::GRIZZLY_BEARS], &[owl], &[]);
    let bears = lk::obj(&e, P1, index::GRIZZLY_BEARS);
    lk::float(&mut e, P0, &[(ManaColor::Blue, 5)]);
    cast_with_floating(&mut e, P0, owl);
    lk::go_on(&mut e);
    lk::aim(&mut e, &[bears], &[]);
    lk::go_on(&mut e);
    match e.pending().clone() {
        Pending::YesNo { player, .. } => {
            assert_eq!(player, P1, "its owner decides");
            e.apply(P1, PlayerAction::YesNo(true)).unwrap();
        }
        Pending::ChooseCastMode {
            player, options, ..
        } => {
            assert_eq!(player, P1, "its owner decides");
            let first = usize::try_from(options[0].index).unwrap();
            e.apply(P1, PlayerAction::ChooseMode(first)).unwrap();
        }
        other => panic!("the owner's choice was expected, got {other:?}"),
    }
    lk::settle(&mut e);
    assert_eq!(lk::top_of(&e, P1, 2)[1], bears);
    assert_eq!(lk::token_names(&e, P0), ["Spirit", "Spirit"]);
    let spirits = tokens_of(&e, P0);
    assert!(spirits.iter().all(|&spirit| pt(&e, spirit) == (1, 1)));
}
