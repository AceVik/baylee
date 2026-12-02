//! `crates/cards/sets/2001/src/ody/obstinate_familiar.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn obstinate_familiar() -> CardIndex {
    card_index("fbfa8b3f-58a7-44ca-8c22-6747b56fdcb9")
}

/// Obstinate Familiar ({R} 1/1 Lizard):
/// "If you would draw a card, you may skip that draw instead."
#[test]
fn obstinate_familiar_may_skip_each_of_your_draws_without_affecting_opponent() {
    let mut e = lk::game(
        SEED,
        &[obstinate_familiar()],
        &[],
        &[index::DIVINATION],
        &[],
    );
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Blue, 1), (ManaColor::Colorless, 2)],
    );
    cast_with_floating(&mut e, lk::P0, index::DIVINATION);

    // Pass priority so Divination begins resolving; first draw asks whether to skip.
    lk::pass_once(&mut e);
    lk::pass_once(&mut e);
    assert!(
        matches!(
            e.pending(),
            Pending::YesNo {
                player,
                prompt: YesNoPrompt::MayDo,
                ..
            } if *player == lk::P0
        ),
        "expected Obstinate Familiar skip-draw offer, got {:?}",
        e.pending()
    );
    // Skip first draw.
    e.apply(lk::P0, PlayerAction::YesNo(true)).unwrap();

    // Second draw asks again; decline to skip and draw the card.
    assert!(
        matches!(
            e.pending(),
            Pending::YesNo {
                player,
                prompt: YesNoPrompt::MayDo,
                ..
            } if *player == lk::P0
        ),
        "expected second skip-draw offer, got {:?}",
        e.pending()
    );
    e.apply(lk::P0, PlayerAction::YesNo(false)).unwrap();
    lk::settle(&mut e);

    assert_eq!(
        hand_size(&e, lk::P0),
        1,
        "skipped one draw, took the second"
    );
    assert_eq!(library_size(&e, lk::P0), 59);

    // Advance to P1's main phase without tolerating any YesNo: P1's draw is never replaced.
    for _ in 0..40 {
        if matches!(e.state().turn.phase, Phase::FirstMain) && e.state().turn.active == lk::P1 {
            break;
        }
        match e.pending().clone() {
            Pending::Priority { player, .. } => {
                e.apply(player, PlayerAction::PassPriority).unwrap();
            }
            Pending::ChooseAttackers { player, .. } => {
                e.apply(player, PlayerAction::DeclareAttackers { attackers: vec![] })
                    .unwrap();
            }
            Pending::ChooseBlockers { player, .. } => {
                e.apply(player, PlayerAction::DeclareBlockers { blockers: vec![] })
                    .unwrap();
            }
            other => panic!("opponent's draw should not ask any replacement question: {other:?}"),
        }
    }
    assert_eq!(hand_size(&e, lk::P1), 1, "opponent drew normally");
}
