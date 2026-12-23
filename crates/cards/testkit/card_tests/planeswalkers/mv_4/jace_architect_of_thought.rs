//! Jace, Architect of Thought: attackers shrink until your next turn, an
//! opponent makes two piles, and a card of each library is cast for nothing.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("2274c7ae-5a40-4fd4-a4ac-6f56b23034e4")
}

/// "+1: Until your next turn, whenever a creature an opponent controls
/// attacks, it gets -1/-0 until end of turn."
#[test]
fn their_attackers_shrink_until_your_next_turn() {
    let ogre = index::GRAY_OGRE;
    let mut e = kit::game_now(SEED, &[card()], &[ogre], &[], &[]);
    let attacker = kit::obj(&e, P1, ogre);
    activate(&mut e, P0, card(), 0);
    kit::settle(&mut e);
    pass_until(
        &mut e,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == P1),
    );
    assert_eq!(pt(&e, attacker), (2, 2));
    let attackers = vec![(attacker, Defender::Player(P0))];
    e.apply(P1, PlayerAction::DeclareAttackers { attackers })
        .unwrap();
    kit::settle(&mut e);
    assert_eq!(pt(&e, attacker), (1, 2));
    kit::through_combat(&mut e);
    assert_eq!(kit::life(&e, P0), 19);
}

/// "−2: Reveal the top three cards of your library. An opponent separates
/// those cards into two piles. Put one pile into your hand and the other on
/// the bottom of your library in any order."
#[test]
fn an_opponent_separates_and_you_choose() {
    let mut e = kit::game_now(SEED, &[card()], &[], &[], &[]);
    let revealed = kit::top_of(&e, P0, 3);
    let size = library_size(&e, P0);
    activate(&mut e, P0, card(), 1);
    let (asked, options) = kit::card_choice(&mut e);
    assert_eq!((asked, options.len()), (P1, 3), "an opponent separates");
    kit::choose(&mut e, &[revealed[0]]);
    let Pending::ChoosePile { player, piles, .. } = e.pending().clone() else {
        panic!("a pile is chosen: {:?}", e.pending());
    };
    assert_eq!(player, P0);
    let two = piles.iter().position(|pile| pile.len() == 2).unwrap();
    e.apply(P0, PlayerAction::ChooseMode(two)).unwrap();
    kit::settle(&mut e);
    assert_eq!(kit::cards_in_hand(&e, P0), 2);
    assert_eq!(library_size(&e, P0), size - 2);
    let bottom = e.state().zones.list(ZoneLocation::Library(P0))[0];
    assert_eq!(bottom, revealed[0]);
}

/// "−8: For each player, search that player's library for a nonland card and
/// exile it, then that player shuffles. You may cast those cards without
/// paying their mana costs."
#[test]
fn a_card_of_each_library_is_cast_for_nothing() {
    let (bolt, bears) = (index::LIGHTNING_BOLT, index::GRIZZLY_BEARS);
    let mut e = kit::game_now(SEED, &[card()], &[], &[bolt], &[bears]);
    let jace = kit::obj(&e, P0, card());
    kit::set_counters(&mut e, jace, CounterKind::Loyalty, 9);
    let mine = kit::put_on_top(&mut e, P0, bolt);
    let theirs = kit::put_on_top(&mut e, P1, bears);
    activate(&mut e, P0, card(), 2);
    for (found, whose) in [(mine, "your library"), (theirs, "theirs too")] {
        let (asked, options) = kit::card_choice(&mut e);
        assert_eq!((asked, options), (P0, vec![found]), "{whose}");
        kit::choose(&mut e, &[found]);
    }
    let (asked, options) = kit::card_choice(&mut e);
    assert_eq!((asked, options.len()), (P0, 2));
    kit::choose(&mut e, &[theirs]);
    assert_eq!(kit::card_choice(&mut e), (P0, vec![mine]));
    kit::choose(&mut e, &[mine]);
    kit::aim(&mut e, &[], &[P1]);
    kit::settle(&mut e);
    assert_eq!(kit::life(&e, P1), 17);
    assert_eq!(on_battlefield(&e, P0, bears), Some(theirs));
}
