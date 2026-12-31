use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0};

#[test]
fn return_the_artifact_and_enchantment_together() {
    let card = card_index("36f71d49-0f64-4b5d-b1ee-bb0af5e9db9a");
    for (revision, before) in [(8, Zone::Hand), (RULES_REVISION, Zone::Graveyard)] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[card],
            &[],
            &[index::SOL_RING, index::GLORIOUS_ANTHEM],
            &[],
        );
        let artifact = lk::into_graveyard(&mut e, P0, index::SOL_RING);
        let enchantment = lk::graveyard_commander(&mut e, index::GLORIOUS_ANTHEM);
        lk::float(&mut e, P0, &[(ManaColor::White, 1)]);
        activate(&mut e, P0, card, 0);
        lk::return_pair(&mut e, artifact, enchantment, before);
        assert!(in_graveyard(&e, P0, card).is_some());
    }
}
