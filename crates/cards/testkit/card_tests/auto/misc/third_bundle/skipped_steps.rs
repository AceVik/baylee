//! Steps and phases a player skips once (CR 614.10), and a draw each other
//! player chooses the size of. Below rules revision 6 four of the cards were
//! stubs and Avizoa only flew.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use lk::{P0, P1};

/// Avizoa (WTH #35): "Flying. {0}: This creature gets +2/+2 until end of turn.
/// You skip your next untap step. Activate only once each turn."
#[test]
fn avizoa_grows_and_its_player_untaps_a_turn_later() {
    let bird = index::AVIZOA;
    assert!(lk::offers_no_ability_at(5, bird));
    let mut e = lk::game_now(SEED, &[bird], &[], &[], &[]);
    let body = lk::obj(&e, P0, bird);
    lk::use_ability(&mut e, P0, bird, 0, &[], &[]);
    assert_eq!(pt(&e, body), (4, 4));
    assert!(!lk::offered(&e, bird, P0, 0), "once each turn");
    lk::attackers_offered(&mut e);
    e.apply(
        P0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(body, baylee_core::ids::Defender::Player(P1))],
        },
    )
    .unwrap();
    lk::next_main(&mut e, P0);
    assert_eq!(lk::life(&e, P1), 16);
    assert!(lk::tapped(&e, body), "the next untap step is skipped");
    lk::next_main(&mut e, P0);
    assert!(!lk::tapped(&e, body), "and only that one");
}

/// Fatigue (UDS #32): "Target player skips their next draw step."
#[test]
fn fatigue_takes_one_draw_step() {
    let mut e = lk::game_now(SEED, &[], &[], &[index::FATIGUE], &[]);
    lk::float(&mut e, P0, &[(ManaColor::Blue, 2)]);
    lk::cast_at(&mut e, P0, index::FATIGUE, &[], &[P1]);
    let held = lk::cards_in_hand(&e, P1);
    lk::next_main(&mut e, P1);
    assert_eq!(lk::cards_in_hand(&e, P1), held);
    lk::next_main(&mut e, P1);
    assert_eq!(lk::cards_in_hand(&e, P1), held + 1);
}

/// Moment of Silence (MMQ #28): "Target player skips their next combat phase
/// this turn." Cast at the player whose turn it is, it leaves no combat; cast
/// at the other one, it is gone before their turn.
#[test]
fn moment_of_silence_skips_combat_in_this_turn_only() {
    let card = index::MOMENT_OF_SILENCE;
    for silenced in [P0, P1] {
        let ogre = [gray_ogre()];
        let mut e = lk::game_now(SEED, &ogre, &ogre, &[card], &[]);
        lk::float(&mut e, P0, &[(ManaColor::White, 1)]);
        lk::cast_at(&mut e, P0, card, &[], &[silenced]);
        let mut asked = false;
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseAttackers { .. })
                || e.state().turn.phase == Phase::SecondMain
        });
        asked |= matches!(e.pending(), Pending::ChooseAttackers { .. });
        assert_eq!(asked, silenced == P1);
        lk::next_main(&mut e, P1);
        assert_eq!(lk::attackers_offered(&mut e).len(), 1);
    }
}

/// Indentured Djinn (MMQ #85): "Flying. When this creature enters, each other
/// player may draw up to three cards."
#[test]
fn indentured_djinn_lets_the_opponent_choose_how_many() {
    for wanted in [0, 3] {
        let mut e = lk::game_now(SEED, &[], &[], &[index::INDENTURED_DJINN], &[]);
        let (mine, theirs) = (lk::cards_in_hand(&e, P0), lk::cards_in_hand(&e, P1));
        lk::float(&mut e, P0, &[(ManaColor::Blue, 3)]);
        cast_with_floating(&mut e, P0, index::INDENTURED_DJINN);
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseNumber { .. })
        });
        let Pending::ChooseNumber {
            player, min, max, ..
        } = e.pending().clone()
        else {
            unreachable!()
        };
        assert_eq!((player, min, max), (P1, 0, 3));
        e.apply(P1, PlayerAction::ChooseNumber(wanted)).unwrap();
        lk::settle(&mut e);
        let drawn = usize::try_from(wanted).unwrap();
        assert_eq!(lk::cards_in_hand(&e, P1), theirs + drawn);
        assert_eq!(lk::cards_in_hand(&e, P0), mine - 1, "each other player");
    }
}

/// Ivory Gargoyle (ME2 #19): "Flying. When this creature dies, return it to the
/// battlefield under its owner's control at the beginning of the next end step
/// and you skip your next draw step. {4}{W}: Exile this creature."
#[test]
fn ivory_gargoyle_comes_back_for_a_draw_step() {
    let gargoyle = index::IVORY_GARGOYLE;
    let mut e = lk::game_now(SEED, &[gargoyle], &[], &[index::LIGHTNING_BOLT], &[]);
    let body = lk::obj(&e, P0, gargoyle);
    lk::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, P0, index::LIGHTNING_BOLT, &[body], &[]);
    assert_eq!(lk::zone_of(&e, body), Zone::Graveyard);
    let held = lk::cards_in_hand(&e, P0);
    lk::next_main(&mut e, P1);
    let back = lk::obj(&e, P0, gargoyle);
    assert_eq!(lk::zone_of(&e, back), Zone::Battlefield);
    lk::next_main(&mut e, P0);
    assert_eq!(lk::cards_in_hand(&e, P0), held, "the draw step is skipped");
    lk::float(&mut e, P0, &[(ManaColor::White, 5)]);
    lk::use_ability(&mut e, P0, gargoyle, 0, &[], &[]);
    assert_eq!(lk::zone_of(&e, back), Zone::Exile);
    lk::next_main(&mut e, P0);
    assert_eq!(lk::cards_in_hand(&e, P0), held + 1, "and only that one");
}
