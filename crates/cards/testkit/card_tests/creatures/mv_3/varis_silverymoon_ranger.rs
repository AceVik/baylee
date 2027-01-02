//! `varis_silverymoon_ranger.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0};
use baylee_core::generated::index;

/// A creature spell each turn walks a dungeon to its end. Then Varis makes a
/// Wolf, Dungeon Crawler comes back to the hand and Sefris brings a creature
/// back to the battlefield, each once.
#[test]
fn a_completed_dungeon_is_heard_by_three() {
    let varis = card_index("bd751b25-9ea7-4ce4-b532-48be281c6da9");
    let sefris = card_index("9b21e056-57e7-4e39-b2b4-2fdf8719d0d2");
    let crawler = card_index("26b53524-9ec5-4ec9-a1e2-73e78959481b");
    let (lions, giant) = (index::SAVANNAH_LIONS, index::HILL_GIANT);
    let hand = [crawler, giant, lions, lions, lions, lions, lions, lions];
    let mut e = lk::game_now(SEED, &[varis, sefris], &[], &hand, &[]);
    let waiting = lk::into_graveyard(&mut e, P0, crawler);
    let back = lk::into_graveyard(&mut e, P0, giant);
    for turn in 0..6 {
        assert!(!lk::token_names(&e, P0).iter().any(|name| name == "Wolf"));
        if turn > 0 {
            lk::next_main(&mut e, P0);
        }
        lk::float(&mut e, P0, &[(ManaColor::White, 1)]);
        cast_with_floating(&mut e, P0, lions);
        let varis = lk::obj(&e, P0, varis);
        lk::resolve_with(&mut e, &[back, varis]);
        if e.state().players[0].dungeons_completed == 1 {
            break;
        }
    }
    assert_eq!(e.state().players[0].dungeons_completed, 1);
    let wolves = lk::token_names(&e, P0)
        .iter()
        .filter(|name| *name == "Wolf")
        .count();
    assert_eq!(wolves, 1);
    assert_eq!(lk::zone_of(&e, waiting), Zone::Hand);
    assert_eq!(lk::zone_of(&e, back), Zone::Battlefield);
}
