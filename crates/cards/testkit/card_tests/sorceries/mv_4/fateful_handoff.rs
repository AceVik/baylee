//! Fateful Handoff — {3}{B} — Sorcery
//! Cards for what a permanent cost, and the permanent for an opponent.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("1ecde43f-e418-437b-8b8f-efe120f96cb3")
}

/// "Draw cards equal to the mana value of target artifact or creature you
/// control. An opponent gains control of that permanent."
#[test]
fn you_draw_its_mana_value_and_they_keep_it() {
    let giant = index::HILL_GIANT;
    let mut e = kit::game_now(SEED, &[giant], &[giant], &[card()], &[]);
    let (mine, theirs) = (kit::obj(&e, P0, giant), kit::obj(&e, P1, giant));
    let held = kit::cards_in_hand(&e, P0);
    let mana = [(ManaColor::Black, 1), (ManaColor::Colorless, 3)];
    kit::float(&mut e, P0, &mana);
    cast_with_floating(&mut e, P0, card());
    let Pending::ChooseTargets { options, .. } = e.pending() else {
        panic!("a target was expected, got {:?}", e.pending())
    };
    assert!(options.contains(&mine) && !options.contains(&theirs));
    kit::aim(&mut e, &[mine], &[]);
    kit::resolve_with(&mut e, &[]);
    assert_eq!(kit::cards_in_hand(&e, P0), held - 1 + 4);
    assert_eq!(e.state().object(mine).unwrap().controller, P1);
    kit::next_main(&mut e, P1);
    assert_eq!(e.state().object(mine).unwrap().controller, P1, "for good");
}
