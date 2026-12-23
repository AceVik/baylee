//! Moonhold — {2}{R/W} — Instant
//! Red holds the lands back, white the creatures, both together both.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("9b515bb8-6e37-4b2d-8d56-bb517c3b267c")
}

/// "Target player can't play lands this turn if {R} was spent to cast this spell
/// and can't cast creature spells this turn if {W} was spent to cast this
/// spell." Cast in the other player's upkeep; what that player may still do is
/// read in their main phase.
#[test]
fn each_color_forbids_its_own_half() {
    for (red, white) in [(1, 0), (0, 1), (1, 1)] {
        let bears = index::GRIZZLY_BEARS;
        let mut e = kit::game_now(SEED, &[], &[], &[card()], &[bears, index::SWAMP]);
        let swamp = in_hand(&e, P1, index::SWAMP).unwrap();
        pass_until(&mut e, |e| e.state().turn.active == P1);
        kit::to_step(&mut e, P0, Step::Upkeep);
        kit::float(
            &mut e,
            P0,
            &[
                (ManaColor::Red, red),
                (ManaColor::White, white),
                (ManaColor::Colorless, 3 - red - white),
            ],
        );
        kit::cast_at(&mut e, P0, card(), &[], &[P1]);
        pass_until(&mut e, |e| {
            e.state().turn.phase == Phase::FirstMain
                && matches!(e.pending(), Pending::Priority { player, .. } if *player == P1)
        });
        kit::float(&mut e, P1, &[(ManaColor::Green, 2)]);
        assert_eq!(priority_offer(&e).lands.contains(&swamp), red == 0);
        assert_eq!(kit::castable(&e, P1, bears), white == 0);
    }
}
