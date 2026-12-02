//! `crates/cards/sets/2000/src/inv/tsabo_s_assassin.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn tsabo_s_assassin() -> CardIndex {
    card_index("4d00c44b-8953-4b18-af73-2944321b6cd1")
}

/// Tsabo's Assassin ({2}{B}{B} 1/1):
/// "{T}: Destroy target creature if it shares a color with the most common
/// color among all permanents or a color tied for most common. A creature
/// destroyed this way can't be regenerated."
#[test]
fn tsabo_s_assassin_destroys_most_common_without_regen_and_ignores_minority_color() {
    // Board: Tsabo's Assassin (B), Lotleth Troll (B/G), Savannah Lions (W).
    // Color counts: Black = 2, Green = 1, White = 1 -> Black is uniquely most common.
    // Targeting Savannah Lions is legal, resolves, and does nothing.
    let mut e_miss = lk::game(
        SEED,
        &[tsabo_s_assassin()],
        &[lotleth_troll(), index::SAVANNAH_LIONS],
        &[],
        &[],
    );
    let lions = lk::obj(&e_miss, lk::P1, index::SAVANNAH_LIONS);
    lk::use_ability(&mut e_miss, lk::P0, tsabo_s_assassin(), 0, &[lions], &[]);
    assert!(
        on_battlefield(&e_miss, lk::P1, index::SAVANNAH_LIONS).is_some(),
        "minority-color creature survives Tsabo's Assassin"
    );

    // Targeting Lotleth Troll (shares Black, the most common color) destroys it
    // through an active regeneration shield.
    let mut e_kill = lk::game(
        SEED,
        &[tsabo_s_assassin()],
        &[lotleth_troll(), index::SAVANNAH_LIONS, swamp()],
        &[],
        &[],
    );
    let troll = lk::obj(&e_kill, lk::P1, lotleth_troll());
    // Pass to P1's main so P1 raises a real regeneration shield on Lotleth Troll.
    reach_their_main_phase(&mut e_kill, lk::P1);
    tap_all_mana(&mut e_kill, lk::P1);
    raise_a_shield(&mut e_kill, lk::P1, troll, 1);

    // P1 passes priority so P0 activates Tsabo's Assassin at instant speed.
    lk::pass_once(&mut e_kill);
    lk::use_ability(&mut e_kill, lk::P0, tsabo_s_assassin(), 0, &[troll], &[]);
    assert!(on_battlefield(&e_kill, lk::P1, lotleth_troll()).is_none());
    assert!(
        in_graveyard(&e_kill, lk::P1, lotleth_troll()).is_some(),
        "most-common-color creature is destroyed and cannot be regenerated"
    );

    // Tie for most common: Tsabo's Assassin (B=1) vs Savannah Lions (W=1) -> destroys Lions.
    let mut e_tie = lk::game(
        SEED,
        &[tsabo_s_assassin()],
        &[index::SAVANNAH_LIONS],
        &[],
        &[],
    );
    let tie_lions = lk::obj(&e_tie, lk::P1, index::SAVANNAH_LIONS);
    lk::use_ability(&mut e_tie, lk::P0, tsabo_s_assassin(), 0, &[tie_lions], &[]);
    assert!(
        in_graveyard(&e_tie, lk::P1, index::SAVANNAH_LIONS).is_some(),
        "color tied for most common is destroyed"
    );
}
