//! `cards/enchantments/mv_5/lost_in_the_woods.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

/// A Forest on top takes the attacker out of combat, any other card does
/// not, and either goes to the bottom without a question.
#[test]
fn the_revealed_card_decides_the_attack_and_goes_to_the_bottom() {
    for lost in [true, false] {
        let mut e = kit::game_now(
            SEED,
            &[index::LOST_IN_THE_WOODS],
            &[index::HILL_GIANT],
            &[index::GRIZZLY_BEARS],
            &[],
        );
        let giant = kit::obj(&e, P1, index::HILL_GIANT);
        pass_until(&mut e, |e| {
            e.state().turn.active == P1 && matches!(e.pending(), Pending::ChooseAttackers { .. })
        });
        if !lost {
            kit::put_on_top(&mut e, P0, index::GRIZZLY_BEARS);
        }
        let library =
            |e: &Engine<RegistryLookup>| e.state().zones.list(ZoneLocation::Library(P0)).clone();
        let before = library(&e);
        let life = kit::life(&e, P0);
        e.apply(
            P1,
            PlayerAction::DeclareAttackers {
                attackers: vec![(giant, Defender::Player(P0))],
            },
        )
        .unwrap();
        kit::settle(&mut e);
        let after = library(&e);
        assert_eq!(after.len(), before.len());
        let (mut left, mut right) = (before.clone(), before);
        left.rotate_left(1);
        right.rotate_right(1);
        assert!(
            after == left || after == right,
            "the top card went under the rest"
        );
        pass_until(&mut e, |e| e.state().turn.phase == Phase::SecondMain);
        assert_eq!(kit::life(&e, P0), life - if lost { 0 } else { 3 });
    }
}
