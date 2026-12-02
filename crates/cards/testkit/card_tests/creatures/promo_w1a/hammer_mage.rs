//! `cards/creatures/promo_w1a/hammer_mage.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn hammer_mage() -> CardIndex {
    card_index("f642a43c-f8cc-44ee-ac6a-5d4b3fbc49af")
}

/// Hammer Mage ({1}{R} 1/1 Human Spellshaper):
/// "{X}{R}, {T}, Discard a card: Destroy all artifacts with mana value X or less."
#[test]
fn hammer_mage_destroys_all_artifacts_with_mana_value_x_or_less() {
    let mut e = lk::game(
        SEED,
        &[hammer_mage(), sol_ring()],
        &[
            index::ORNITHOPTER,
            index::MIND_STONE,
            chromatic_lantern(),
            grizzly_bears(),
        ],
        &[mountain()],
        &[],
    );
    let mage = lk::obj(&e, lk::P0, hammer_mage());
    let fodder = in_hand(&e, lk::P0, mountain()).unwrap();

    // Float {2}{R} and activate for X = 2, discarding Mountain.
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 3)]);
    activate(&mut e, lk::P0, hammer_mage(), 0);
    let mut asked_x = false;
    let mut asked_discard = false;
    for _ in 0..4 {
        match e.pending().clone() {
            Pending::ChooseNumber { player, max, .. } => {
                assert_eq!(player, lk::P0);
                assert!(max >= 2);
                asked_x = true;
                e.apply(lk::P0, PlayerAction::ChooseNumber(2)).unwrap();
            }
            Pending::ChooseCards {
                player,
                options,
                prompt,
                ..
            } => {
                assert_eq!(player, lk::P0);
                assert_eq!(prompt, ChoicePrompt::CostDiscard);
                assert!(options.contains(&fodder));
                asked_discard = true;
                e.apply(
                    lk::P0,
                    PlayerAction::ChooseObjects {
                        objects: vec![fodder],
                    },
                )
                .unwrap();
            }
            Pending::Priority { .. } => break,
            other => panic!("unexpected prompt during Hammer Mage activation: {other:?}"),
        }
    }
    assert!(asked_x && asked_discard);
    assert!(lk::tapped(&e, mage));
    assert!(in_graveyard(&e, lk::P0, mountain()).is_some());
    assert_eq!(lk::pool_total(&e, lk::P0), 0);

    lk::settle(&mut e);

    // Artifacts with MV <= 2 are destroyed for all players.
    assert!(in_graveyard(&e, lk::P0, sol_ring()).is_some());
    assert!(in_graveyard(&e, lk::P1, index::ORNITHOPTER).is_some());
    assert!(in_graveyard(&e, lk::P1, index::MIND_STONE).is_some());
    // Artifact with MV 3 and nonartifact creature with MV 2 survive.
    assert!(on_battlefield(&e, lk::P1, chromatic_lantern()).is_some());
    assert!(on_battlefield(&e, lk::P1, grizzly_bears()).is_some());
}
