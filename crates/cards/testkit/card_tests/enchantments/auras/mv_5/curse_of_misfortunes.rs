//! Curse of Misfortunes: each upkeep another Curse, of a name that player
//! doesn't have yet.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("b03c7c8d-8206-45cd-8ead-8f7b35c03a7a")
}

/// "At the beginning of your upkeep, you may search your library for a Curse
/// card that doesn't have the same name as a Curse attached to enchanted player,
/// put it onto the battlefield attached to that player, then shuffle."
#[test]
fn each_upkeep_another_curse_joins_it() {
    let (blood, thirst) = (index::CURSE_OF_BLOODLETTING, index::CURSE_OF_EXHAUSTION);
    let mut e = kit::game_now(SEED, &[], &[], &[card(), card(), blood, thirst], &[]);
    let first = in_hand(&e, P0, card()).unwrap();
    kit::float(&mut e, P0, &[(ManaColor::Black, 5)]);
    cast_with_floating(&mut e, P0, card());
    kit::aim(&mut e, &[], &[P1]);
    kit::settle(&mut e);
    assert_eq!(e.state().object(first).unwrap().attached_player(), Some(P1));
    let twin = kit::put_on_top(&mut e, P0, card());
    let blood = kit::put_on_top(&mut e, P0, blood);
    pass_until(&mut e, |e| e.state().turn.active == P1);
    assert_eq!(kit::until_asked(&mut e), P0);
    kit::yes_no(&mut e, true);
    let (asked, offered) = kit::card_choice(&mut e);
    assert_eq!(
        (asked, offered),
        (P0, vec![blood]),
        "not a second Curse of Misfortunes"
    );
    kit::choose(&mut e, &[blood]);
    kit::settle(&mut e);
    assert_eq!(e.state().object(blood).unwrap().attached_player(), Some(P1));
    assert_eq!(kit::zone_of(&e, twin), Zone::Library);
}
