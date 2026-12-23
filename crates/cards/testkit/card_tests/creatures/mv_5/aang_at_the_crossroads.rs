//! Aang: finds a friend, and grows up when one is lost.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

const AANG: CardIndex = index::AANG_AT_THE_CROSSROADS;
const BEARS: CardIndex = index::GRIZZLY_BEARS;
const WURM: CardIndex = index::CRAW_WURM;

/// "You may put a creature card with mana value 4 or less from among them onto
/// the battlefield."
#[test]
fn a_small_creature_of_the_top_five_comes_along() {
    let mut e = kit::game_now(SEED, &[], &[], &[AANG, WURM, BEARS], &[]);
    let bears = kit::put_on_top(&mut e, P0, BEARS);
    let wurm = kit::put_on_top(&mut e, P0, WURM);
    kit::float(
        &mut e,
        P0,
        &[
            (ManaColor::Green, 3),
            (ManaColor::White, 1),
            (ManaColor::Blue, 1),
        ],
    );
    e.apply(
        P0,
        PlayerAction::CastSpell {
            card: in_hand(&e, P0, AANG).unwrap(),
        },
    )
    .unwrap();
    let (player, offered) = kit::card_choice(&mut e);
    assert_eq!((player, offered), (P0, vec![bears]), "not {wurm:?}");
    kit::choose(&mut e, &[bears]);
    kit::settle(&mut e);
    assert_eq!(kit::obj(&e, P0, BEARS), bears);
}

/// "When another creature you control leaves the battlefield, transform Aang at
/// the beginning of the next upkeep": two that leave turn him over once (CR
/// 701.27g), and his other face gives land creatures vigilance and bends a
/// land each combat.
#[test]
fn a_lost_friend_makes_him_the_savior_at_the_next_upkeep() {
    let mut e = kit::game_now(SEED, &[AANG, BEARS, WURM, index::FOREST], &[], &[], &[]);
    let aang = kit::obj(&e, P0, AANG);
    let gone = [kit::obj(&e, P0, BEARS), kit::obj(&e, P0, WURM)];
    bury(&mut e, &gone);
    e.refresh_offer();
    kit::settle(&mut e);
    assert_eq!(pt(&e, aang), (3, 3));
    kit::to_step(&mut e, P1, Step::Draw);
    assert_eq!(
        pt(&e, aang),
        (4, 4),
        "at the next upkeep of anybody, and once"
    );
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    assert_eq!(e.state().turn.active, P0);
    let forest = kit::obj(&e, P0, index::FOREST);
    kit::aim(&mut e, &[forest], &[]);
    let able = kit::attackers_offered(&mut e);
    assert!(able.contains(&forest), "it has haste");
    assert_eq!(pt(&e, forest), (2, 2));
    kit::declare(&mut e, &[forest]);
    assert!(!kit::tapped(&e, forest), "vigilance");
}
