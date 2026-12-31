#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0};

#[test]
fn deepway_navigator_includes_a_kindred_artifact() {
    super::legends_kit::kindred_static(baylee_core::generated::index::DEEPWAY_NAVIGATOR);
}

#[test]
fn only_three_merfolk_turn_on_the_bonus() {
    let navigator = card_index("812df594-75af-494f-be09-5f9633aca46a");
    for revision in [8, RULES_REVISION] {
        for (attacker, power) in [
            (index::GRIZZLY_BEARS, 2),
            (index::MERFOLK_OF_THE_PEARL_TRIDENT, 3),
        ] {
            let mut e = lk::game_at(
                revision,
                SEED,
                &[navigator, attacker, attacker, attacker],
                &[],
                &[],
                &[],
            );
            let source = lk::obj(&e, P0, navigator);
            let attackers = lk::attackers_offered(&mut e)
                .into_iter()
                .filter(|&id| id != source)
                .collect::<Vec<_>>();
            assert_eq!(attackers.len(), 3);
            lk::declare(&mut e, &attackers);
            assert_eq!(
                pt(&e, source),
                (power, 2),
                "revision {revision}, attacking with {attacker:?}"
            );
        }
    }
}
