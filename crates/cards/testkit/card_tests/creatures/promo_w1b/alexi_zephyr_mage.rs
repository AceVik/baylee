//! `crates/cards/sets/2000/src/pcy/alexi_zephyr_mage.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn alexi_zephyr_mage() -> CardIndex {
    card_index("3f60de36-ed63-4d08-a012-fc16e91da46d")
}

/// Alexi, Zephyr Mage ({3}{U}{U} 3/3 Legendary Human Spellshaper):
/// "{X}{U}, {T}, Discard two cards: Return X target creatures to their owners' hands."
#[test]
fn alexi_zephyr_mage_requires_two_cards_and_bounces_x_target_creatures() {
    // Only 1 card in hand: cannot pay "Discard two cards".
    let mut e_one = lk::game(
        SEED,
        &[alexi_zephyr_mage()],
        &[index::GRIZZLY_BEARS],
        &[forest()],
        &[],
    );
    lk::float(
        &mut e_one,
        lk::P0,
        &[(ManaColor::Blue, 1), (ManaColor::Colorless, 2)],
    );
    assert!(
        !lk::offered(&e_one, alexi_zephyr_mage(), lk::P0, 0),
        "Alexi requires at least two cards in hand"
    );

    // X = 2 with 2 cards in hand: returns 2 target creatures, leaves the 3rd on board.
    let mut e = lk::game(
        SEED,
        &[alexi_zephyr_mage()],
        &[
            index::GRIZZLY_BEARS,
            index::HILL_GIANT,
            index::SAVANNAH_LIONS,
        ],
        &[forest(), plains()],
        &[],
    );
    let alexi = lk::obj(&e, lk::P0, alexi_zephyr_mage());
    let bears = lk::obj(&e, lk::P1, index::GRIZZLY_BEARS);
    let giant = lk::obj(&e, lk::P1, index::HILL_GIANT);
    let f = in_hand(&e, lk::P0, forest()).unwrap();
    let p = in_hand(&e, lk::P0, plains()).unwrap();

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Blue, 1), (ManaColor::Colorless, 2)],
    );
    activate(&mut e, lk::P0, alexi_zephyr_mage(), 0);
    assert!(
        matches!(e.pending(), Pending::ChooseNumber { player, .. } if *player == lk::P0),
        "expected X choice, got {:?}",
        e.pending()
    );
    e.apply(lk::P0, PlayerAction::ChooseNumber(2)).unwrap();
    lk::aim(&mut e, &[bears, giant], &[]);

    for _ in 0..4 {
        match e.pending().clone() {
            Pending::ChooseCards {
                player, options, ..
            } => {
                let pick = if options.contains(&f) {
                    f
                } else if options.contains(&p) {
                    p
                } else {
                    options[0]
                };
                e.apply(
                    player,
                    PlayerAction::ChooseObjects {
                        objects: vec![pick],
                    },
                )
                .unwrap();
            }
            Pending::Priority { .. } => break,
            other => panic!("unexpected pending while paying discard costs: {other:?}"),
        }
    }
    assert!(lk::tapped(&e, alexi));
    lk::settle(&mut e);

    assert!(on_battlefield(&e, lk::P1, index::GRIZZLY_BEARS).is_none());
    assert!(in_hand(&e, lk::P1, index::GRIZZLY_BEARS).is_some());
    assert!(on_battlefield(&e, lk::P1, index::HILL_GIANT).is_none());
    assert!(in_hand(&e, lk::P1, index::HILL_GIANT).is_some());
    assert!(
        on_battlefield(&e, lk::P1, index::SAVANNAH_LIONS).is_some(),
        "untargeted creature stays on the battlefield"
    );
    assert_eq!(hand_size(&e, lk::P0), 0);
    assert_eq!(
        e.state().zones.list(ZoneLocation::Graveyard(lk::P0)).len(),
        2
    );
}
