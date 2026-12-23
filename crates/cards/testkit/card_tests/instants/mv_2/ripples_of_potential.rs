//! Ripples of Potential — {1}{U} — Instant
//! What grew may step out of the world.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_card_testkit::card_tests::partials_w1b_kit::drive;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("45bcebd0-5e93-4433-b92f-b4c161d04bd6")
}

/// "Proliferate, then choose any number of permanents you control that had a
/// counter put on them this way. Those permanents phase out." The other
/// player's creature grew too and is no choice, and yours that did not grow is
/// none either.
#[test]
fn only_yours_that_grew_may_phase_out() {
    let (bears, elf, wurm, giant) = (
        index::GRIZZLY_BEARS,
        index::LLANOWAR_ELVES,
        index::CRAW_WURM,
        index::HILL_GIANT,
    );
    let mut e = kit::game_now(SEED, &[bears, elf, wurm], &[giant], &[card()], &[]);
    let [bears, elf, wurm] = [bears, elf, wurm].map(|c| kit::obj(&e, P0, c));
    let giant = kit::obj(&e, P1, giant);
    for id in [bears, elf, wurm, giant] {
        kit::set_counters(&mut e, id, CounterKind::P1P1, 1);
    }
    kit::float(
        &mut e,
        P0,
        &[(ManaColor::Blue, 1), (ManaColor::Colorless, 1)],
    );
    cast_with_floating(&mut e, P0, card());
    let mut phasing = 0;
    drive(&mut e, stack_is_empty, |_, pending| match pending {
        Pending::ChooseCards {
            prompt: ChoicePrompt::Proliferate,
            ..
        } => Some(PlayerAction::ChooseObjects {
            objects: vec![bears, elf, giant],
        }),
        Pending::ChooseCards {
            player,
            options,
            min,
            ..
        } => {
            assert_eq!((*player, *min), (P0, 0));
            assert_eq!(options.len(), 2);
            assert!(!options.contains(&wurm) && !options.contains(&giant));
            phasing += 1;
            Some(PlayerAction::ChooseObjects {
                objects: vec![bears],
            })
        }
        _ => None,
    });
    assert_eq!(phasing, 1);
    let state = |id: ObjectId| {
        let o = e.state().object(id).unwrap();
        (
            o.counters.get(CounterKind::P1P1),
            o.status.contains(Status::PHASED_OUT),
        )
    };
    assert_eq!(state(bears), (2, true));
    assert_eq!(state(elf), (2, false));
    assert_eq!(state(wurm), (1, false));
    assert_eq!(state(giant), (2, false));
}
