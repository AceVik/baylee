//! Lich's Mastery: life gained draws, life lost exiles, and without it the
//! game is lost.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("785c306c-471c-4699-8ab2-43c253d569cf")
}

/// "Whenever you gain life, draw that many cards."
#[test]
fn life_gained_draws_that_many_cards() {
    let salve = healing_salve();
    let mut e = kit::game_now(SEED, &[card()], &[], &[salve], &[]);
    kit::float(&mut e, P0, &[(ManaColor::White, 1)]);
    kit::cast_modal(&mut e, P0, salve, 0, 0, &[], &[P0]);
    assert_eq!((kit::life(&e, P0), kit::cards_in_hand(&e, P0)), (23, 3));
}

/// "For each 1 life you lost, exile a permanent you control or a card from
/// your hand or graveyard": three things of the player's choice from all
/// three places, and never an opponent's.
#[test]
fn life_lost_exiles_from_the_board_the_hand_and_the_graveyard() {
    let (ogre, bears, bolt) = (
        index::GRAY_OGRE,
        index::GRIZZLY_BEARS,
        index::LIGHTNING_BOLT,
    );
    let mut e = kit::game_now(SEED, &[card(), ogre], &[ogre], &[bolt, bears, bears], &[]);
    let [mastery, mine, theirs] = [
        kit::obj(&e, P0, card()),
        kit::obj(&e, P0, ogre),
        kit::obj(&e, P1, ogre),
    ];
    let buried = kit::into_graveyard(&mut e, P0, bears);
    let held = in_hand(&e, P0, bears).unwrap();
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, P0, bolt);
    kit::aim(&mut e, &[], &[P0]);
    let (player, options) = kit::card_choice(&mut e);
    assert_eq!(player, P0);
    assert!(matches!(
        e.pending(),
        Pending::ChooseCards { min: 3, max: 3, .. }
    ));
    assert!(
        [mastery, mine, buried, held]
            .iter()
            .all(|id| options.contains(id))
    );
    assert!(!options.contains(&theirs));
    kit::choose(&mut e, &[mine, buried, held]);
    kit::settle(&mut e);
    assert!(
        [mine, buried, held]
            .iter()
            .all(|&id| kit::zone_of(&e, id) == Zone::Exile)
    );
    assert_eq!(kit::life(&e, P0), 17);
}

/// "You can't lose the game": not at zero life or less, but "when Lich's
/// Mastery leaves the battlefield, you lose the game".
#[test]
fn without_it_the_game_is_lost() {
    let bolt = index::LIGHTNING_BOLT;
    let mut e = kit::game_now(SEED, &[card()], &[], &[bolt], &[]);
    let mastery = kit::obj(&e, P0, card());
    e.dev_state_mut(P0).unwrap().players[0].life = 1;
    e.refresh_offer();
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, P0, bolt);
    kit::aim(&mut e, &[], &[P0]);
    // The spell itself has reached the graveyard: with the enchantment that
    // makes two things for three life.
    let (_, options) = kit::card_choice(&mut e);
    assert_eq!(kit::life(&e, P0), -2);
    assert_eq!(options.len(), 2);
    assert!(!e.state().players[0].has_lost());
    kit::choose(&mut e, &options);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::GameOver(_)));
    assert_eq!(kit::zone_of(&e, mastery), Zone::Exile);
    assert!(e.state().players[0].has_lost());
    assert!(!e.state().players[1].has_lost());
}
