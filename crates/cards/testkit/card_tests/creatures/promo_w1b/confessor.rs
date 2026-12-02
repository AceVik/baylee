//! `crates/cards/sets/2001/src/ody/confessor.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn confessor() -> CardIndex {
    card_index("b78973fa-a4cb-4927-8a75-6b1c963c1c0c")
}

/// Resolves a Mind Rot targeting `victim` while driving Confessor's "you may
/// gain 1 life" triggers using `decisions` in order.
fn cast_mind_rot_with_confessor_answers(
    e: &mut Engine<RegistryLookup>,
    victim: PlayerId,
    decisions: &[bool],
) {
    lk::float(
        e,
        lk::P0,
        &[(ManaColor::Black, 1), (ManaColor::Colorless, 2)],
    );
    lk::announce(e, lk::P0, index::MIND_ROT, 0, 0, &[], &[victim]);
    let mut answered = 0;
    for _ in 0..40 {
        if at_rest(e, lk::P0) {
            break;
        }
        match e.pending().clone() {
            Pending::Priority { player, .. } => {
                e.apply(player, PlayerAction::PassPriority).unwrap();
            }
            Pending::ChooseCards {
                player,
                options,
                min,
                ..
            } => {
                let pick: Vec<ObjectId> = options.into_iter().take(usize::from(min)).collect();
                e.apply(player, PlayerAction::ChooseObjects { objects: pick })
                    .unwrap();
            }
            Pending::YesNo {
                player,
                prompt: YesNoPrompt::MayDo,
                ..
            } => {
                assert_eq!(
                    player,
                    lk::P0,
                    "Confessor's controller makes the may choice"
                );
                let take = decisions[answered];
                answered += 1;
                e.apply(player, PlayerAction::YesNo(take)).unwrap();
            }
            other => panic!("unexpected pending during Confessor resolution: {other:?}"),
        }
    }
    assert_eq!(
        answered,
        decisions.len(),
        "expected one Confessor trigger per discarded card"
    );
}

/// Confessor ({W} 1/1 Human Cleric):
/// "Whenever a player discards a card, you may gain 1 life."
#[test]
fn confessor_triggers_on_any_players_discard_and_respects_may() {
    let mut e = lk::game(
        SEED,
        &[confessor()],
        &[],
        &[index::MIND_ROT, index::MIND_ROT, forest(), plains()],
        &[island(), swamp()],
    );

    // Opponent discards two cards -> two triggers; accept first, decline second (+1 life).
    cast_mind_rot_with_confessor_answers(&mut e, lk::P1, &[true, false]);
    assert_eq!(lk::life(&e, lk::P0), 21);

    // Controller discards two cards -> two triggers; accept both (+2 life).
    cast_mind_rot_with_confessor_answers(&mut e, lk::P0, &[true, true]);
    assert_eq!(lk::life(&e, lk::P0), 23);
}
