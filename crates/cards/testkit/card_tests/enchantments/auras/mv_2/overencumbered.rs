//! Overencumbered: three gifts, and a toll for each of them.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("54400ec3-f2ab-4cdf-9731-e04281bf7e90")
}

/// Enchants the opponent and answers for them at their beginning of combat;
/// whether they are asked for attackers afterwards.
#[track_caller]
fn combat_after(pays: bool) -> bool {
    let mut e = kit::game_now(SEED, &[], &[index::GRIZZLY_BEARS], &[card()], &[]);
    kit::float(
        &mut e,
        P0,
        &[(ManaColor::White, 1), (ManaColor::Colorless, 1)],
    );
    kit::cast_at(&mut e, P0, card(), &[], &[P1]);
    assert_eq!(tokens_of(&e, P1).len(), 3, "a Clue, a Food and a Junk");
    assert!(tokens_of(&e, P0).is_empty());

    pass_until(&mut e, |e| {
        e.state().turn.active == P1
            && !stack_is_empty(e)
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == P1)
    });
    kit::float(&mut e, P1, &[(ManaColor::Colorless, 3)]);
    assert_eq!(kit::until_asked(&mut e), P1);
    kit::yes_no(&mut e, pays);
    assert_eq!(kit::pool_total(&e, P1), if pays { 0 } else { 3 });
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { attackers, .. } if !attackers.is_empty())
            || e.state().turn.phase == Phase::SecondMain
    });
    matches!(e.pending(), Pending::ChooseAttackers { .. })
}

/// "At the beginning of combat on enchanted opponent's turn, that player may
/// pay {1} for each artifact they control. If they don't, creatures can't
/// attack this combat."
#[test]
fn three_artifacts_cost_three_or_nobody_attacks() {
    assert!(combat_after(true));
    assert!(!combat_after(false));
}
