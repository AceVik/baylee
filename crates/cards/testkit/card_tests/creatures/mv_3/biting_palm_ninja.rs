//! Biting-Palm Ninja, played: the menace counter it enters with buys one card out of the damaged player's hand.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("5c22447b-7a7f-4a27-8d3b-1bb664ea94c3")
}

/// "Whenever this creature deals combat damage to a player, you may remove a menace counter from
/// it. When you do, that player reveals their hand and you choose a nonland card from it. Exile
/// that card."
#[test]
fn the_menace_counter_buys_one_card_once() {
    let mut e = kit::game_now(
        SEED,
        &[ornithopter()],
        &[],
        &[card()],
        &[gray_ogre(), grizzly_bears(), forest()],
    );
    let thopter = kit::obj(&e, P0, ornithopter());
    let ogre = in_hand(&e, P1, gray_ogre()).unwrap();
    let bears = in_hand(&e, P1, grizzly_bears()).unwrap();
    kit::attack(&mut e, &[thopter]);
    kit::block(&mut e, &[]);
    kit::float(&mut e, P0, &[(ManaColor::Black, 3)]);
    activate(&mut e, P0, card(), 0);
    kit::choose(&mut e, &[thopter]);
    kit::settle(&mut e);
    let ninja = kit::obj(&e, P0, card());
    assert!(keywords(&e, ninja).contains(KeywordSet::MENACE));

    let (chooser, offered) = kit::card_choice(&mut e);
    assert_eq!(chooser, P0);
    assert_eq!(offered.len(), 2, "a nonland card: {offered:?}");
    assert!(offered.contains(&ogre) && offered.contains(&bears));
    kit::choose(&mut e, &[ogre]);
    kit::through_combat(&mut e);
    assert_eq!(kit::zone_of(&e, ogre), Zone::Exile);
    assert_eq!(kit::zone_of(&e, bears), Zone::Hand);
    assert!(!keywords(&e, ninja).contains(KeywordSet::MENACE));

    // Without a counter to remove the next hit exiles nothing.
    kit::next_main(&mut e, P0);
    kit::attack(&mut e, &[ninja]);
    kit::block(&mut e, &[]);
    kit::through_combat(&mut e);
    assert_eq!(kit::life(&e, P1), 14);
    assert_eq!(kit::zone_of(&e, bears), Zone::Hand);
}
