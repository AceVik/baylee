//! Invigorate: an opponent's life for the mana.

use super::*;
use baylee_card_testkit::card_tests::cost_kit as pay;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("9264c198-76c7-4ac0-9334-37c691de1b54")
}

/// "If you control a Forest, rather than pay this spell's mana cost, you may
/// have an opponent gain 3 life. Target creature gets +4/+4 until end of
/// turn."
#[test]
fn an_opponent_gains_three_life_for_it() {
    let bears = index::GRIZZLY_BEARS;
    let mut e = kit::game_now(SEED, &[forest(), bears], &[], &[card()], &[]);
    let bear = kit::obj(&e, P0, bears);
    let spell = pay::cast_as(&mut e, P0, card(), CastModeKind::Alternative(0));
    assert_eq!(
        kit::life(&e, P1),
        20,
        "a cost is paid after the target is chosen"
    );
    kit::aim(&mut e, &[bear], &[]);
    pay::is_cast(&e, P0, spell);
    assert_eq!(kit::life(&e, P1), 23, "as it is cast, not as it resolves");
    kit::settle(&mut e);
    assert_eq!(pt(&e, bear), (6, 6));
}

/// Without a Forest, or with a Forest only the opponent controls, or while
/// the opponent can't gain life, it costs its mana.
#[test]
fn the_way_needs_a_forest_and_an_opponent_who_can_gain_life() {
    let bears = index::GRIZZLY_BEARS;
    for (mine, theirs, open) in [
        (vec![forest(), bears], vec![], true),
        (vec![island(), bears], vec![forest()], false),
        (
            vec![forest(), bears, index::EREBOS_GOD_OF_THE_DEAD],
            vec![],
            false,
        ),
    ] {
        let e = kit::game_now(SEED, &mine, &theirs, &[card()], &[]);
        assert_eq!(
            kit::castable(&e, P0, card()),
            open,
            "{mine:?} against {theirs:?}"
        );
    }
}

/// With several opponents the caster names the one, among those who can gain
/// life.
#[test]
fn the_caster_names_the_opponent() {
    let bears = index::GRIZZLY_BEARS;
    let mut e = Duel::table(SEED, forest(), 3)
        .battlefield(0, &[forest(), bears])
        .hand(0, &[card()])
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, P0);
    let bear = kit::obj(&e, P0, bears);
    let third = PlayerId::new(2);
    let spell = pay::cast_as(&mut e, P0, card(), CastModeKind::Alternative(0));
    kit::aim(&mut e, &[bear], &[]);
    let Pending::ChoosePlayer { player, options } = e.pending().clone() else {
        panic!("which opponent gains the life, got {:?}", e.pending());
    };
    assert_eq!((player, options), (P0, vec![P1, third]));
    e.apply(P0, PlayerAction::ChoosePlayer(third)).unwrap();
    pay::is_cast(&e, P0, spell);
    assert_eq!((kit::life(&e, P1), kit::life(&e, third)), (20, 23));
}
