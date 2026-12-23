//! Myr Battlesphere: four Myr come with it, and those that tap make its
//! attack larger and burn.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("c53ba31a-ba27-4e17-9a92-311acb1cab29")
}

/// "Create four 1/1 colorless Myr artifact creature tokens."
#[test]
fn four_myr_come_with_it() {
    let mut e = kit::game_now(SEED, &[], &[], &[card()], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Colorless, 7)]);
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    let tokens = tokens_of(&e, P0);
    assert_eq!(tokens.len(), 4);
    assert!(
        tokens
            .iter()
            .all(|&t| pt(&e, t) == (1, 1) && !kit::tapped(&e, t))
    );
}

/// "You may tap X untapped Myr you control. If you do, this creature gets
/// +X/+0 until end of turn and deals X damage to the player or planeswalker
/// it's attacking." It has tapped to attack itself, and so is not one of them.
#[test]
fn the_myr_that_tap_are_counted_twice() {
    for tapping in [0_usize, 3] {
        let mut e = kit::game_now(SEED, &[], &[], &[card()], &[]);
        kit::float(&mut e, P0, &[(ManaColor::Colorless, 7)]);
        kit::cast_at(&mut e, P0, card(), &[], &[]);
        kit::next_main(&mut e, P0);
        let (sphere, tokens) = (kit::obj(&e, P0, card()), tokens_of(&e, P0));
        let able = kit::attackers_offered(&mut e);
        assert!(able.contains(&sphere));
        let attackers = vec![(sphere, Defender::Player(P1))];
        e.apply(P0, PlayerAction::DeclareAttackers { attackers })
            .unwrap();
        let (player, options) = kit::card_choice(&mut e);
        assert_eq!((player, options.len()), (P0, 4));
        assert!(!options.contains(&sphere));
        kit::choose(&mut e, &tokens[..tapping]);
        kit::settle(&mut e);
        let x = i16::try_from(tapping).unwrap();
        assert_eq!(pt(&e, sphere), (4 + x, 7));
        assert_eq!(kit::life(&e, P1), 20 - i32::from(x));
        let tapped = tokens.iter().filter(|&&t| kit::tapped(&e, t)).count();
        assert_eq!(tapped, tapping);
        kit::through_combat(&mut e);
        assert_eq!(kit::life(&e, P1), 20 - i32::from(x) - i32::from(4 + x));
    }
}
