//! Dawn's Reflection: the enchanted land adds two more mana in any
//! combination of colors.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("362b7838-3b70-4a00-8c26-1c8b8a3b6acf")
}

/// "Whenever enchanted land is tapped for mana, its controller adds an
/// additional two mana in any combination of colors."
#[test]
fn the_two_mana_may_have_two_colors() {
    let forest = index::FOREST;
    let mut e = kit::game_now(SEED, &[forest], &[], &[card()], &[]);
    let land = kit::obj(&e, P0, forest);
    kit::float(&mut e, P0, &[(ManaColor::Green, 4)]);
    kit::cast_at(&mut e, P0, card(), &[land], &[]);
    e.apply(P0, PlayerAction::ActivateManaAbility { source: land })
        .unwrap();
    for color in [ManaColor::Blue, ManaColor::Red] {
        let Pending::ChooseColor { player, options } = e.pending().clone() else {
            panic!("a color for each mana: {:?}", e.pending());
        };
        assert_eq!((player, options.len()), (P0, 5));
        e.apply(P0, PlayerAction::ChooseColor(color)).unwrap();
    }
    assert!(stack_is_empty(&e), "a mana ability");
    for color in [ManaColor::Green, ManaColor::Blue, ManaColor::Red] {
        assert_eq!(kit::pool_of(&e, P0, color), 1, "{color:?}");
    }
    assert_eq!(kit::pool_total(&e, P0), 3);
}
