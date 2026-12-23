//! Spark of Creativity — {R} — Sorcery
//! The top card is either the size of the blow or a card to play.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_card_testkit::card_tests::partials_w1b_kit::drive;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("22504fd0-0353-4ef0-baf4-4b7be28d1a66")
}

/// Aims at a Craw Wurm with a Hill Giant on top of the library; `burn` answers
/// whether to deal the damage. Returns the Wurm and the Giant.
fn spark(burn: bool) -> (Engine<RegistryLookup>, ObjectId, ObjectId) {
    let (wurm, giant) = (index::CRAW_WURM, index::HILL_GIANT);
    let mut e = kit::game_now(SEED, &[], &[wurm], &[card(), giant], &[]);
    let (wurm, giant) = (kit::obj(&e, P1, wurm), kit::put_on_top(&mut e, P0, giant));
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, P0, card());
    kit::aim(&mut e, &[wurm], &[]);
    let mut asked = 0;
    drive(&mut e, stack_is_empty, |e, pending| match pending {
        Pending::YesNo { player, .. } => {
            assert_eq!(*player, P0);
            assert_eq!(
                kit::zone_of(e, giant),
                Zone::Exile,
                "seen before the choice"
            );
            asked += 1;
            Some(PlayerAction::YesNo(burn))
        }
        _ => None,
    });
    assert_eq!(asked, 1);
    (e, wurm, giant)
}

/// "You may have Spark of Creativity deal damage to that creature equal to the
/// exiled card's mana value." Four damage, and the card is not to be played.
#[test]
fn the_exiled_giant_burns_for_four() {
    let (mut e, wurm, giant) = spark(true);
    assert_eq!(kit::zone_of(&e, wurm), Zone::Graveyard);
    kit::float(
        &mut e,
        P0,
        &[(ManaColor::Red, 1), (ManaColor::Colorless, 3)],
    );
    assert!(!priority_offer(&e).castable.contains(&giant));
}

/// "If you don't, you may play that card until end of turn."
#[test]
fn or_the_giant_is_cast_this_turn() {
    let (mut e, wurm, giant) = spark(false);
    assert_eq!(kit::damage_on(&e, wurm), 0);
    let mana = [(ManaColor::Red, 1), (ManaColor::Colorless, 3)];
    kit::float(&mut e, P0, &mana);
    assert!(priority_offer(&e).castable.contains(&giant));
    kit::next_main(&mut e, P0);
    kit::float(&mut e, P0, &mana);
    assert!(
        !priority_offer(&e).castable.contains(&giant),
        "only this turn"
    );
    assert_eq!(kit::zone_of(&e, giant), Zone::Exile);
}
