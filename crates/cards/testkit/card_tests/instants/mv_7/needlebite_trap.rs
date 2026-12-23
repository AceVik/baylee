//! Needlebite Trap: five life change sides, for one black mana once an
//! opponent has gained life.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("c8fedb0e-27d5-4fae-8058-3e9666a9661d")
}

/// "If an opponent gained life this turn, you may pay {B} rather than pay this
/// spell's mana cost. Target player loses 5 life and you gain 5 life."
#[test]
fn an_opponents_life_gain_makes_it_cost_one_black_mana() {
    let (bears, swords) = (index::GRIZZLY_BEARS, index::SWORDS_TO_PLOWSHARES);
    let mut e = kit::game_now(SEED, &[bears], &[bears], &[card(), swords, swords], &[]);
    let (mine, theirs) = (kit::obj(&e, P0, bears), kit::obj(&e, P1, bears));
    kit::float(&mut e, P0, &[(ManaColor::White, 1)]);
    kit::cast_at(&mut e, P0, swords, &[mine], &[]);
    assert_eq!(kit::life(&e, P0), 22);
    kit::float(&mut e, P0, &[(ManaColor::Black, 1)]);
    assert!(
        !kit::castable(&e, P0, card()),
        "your own life gain is not an opponent's"
    );
    kit::float(&mut e, P0, &[(ManaColor::White, 1)]);
    kit::cast_at(&mut e, P0, swords, &[theirs], &[]);
    assert_eq!(kit::life(&e, P1), 22);
    // Swords took the white mana, or the black: one black mana is there again.
    if kit::pool_of(&e, P0, ManaColor::Black) == 0 {
        kit::float(&mut e, P0, &[(ManaColor::Black, 1)]);
    }
    assert!(kit::castable(&e, P0, card()));
    cast_with_floating(&mut e, P0, card());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let trap = choose_cast_kind(&e, CastModeKind::Alternative(0));
        e.apply(P0, PlayerAction::ChooseMode(trap)).unwrap();
    }
    kit::aim(&mut e, &[], &[P1]);
    kit::settle(&mut e);
    assert_eq!((kit::life(&e, P1), kit::life(&e, P0)), (17, 27));
}
