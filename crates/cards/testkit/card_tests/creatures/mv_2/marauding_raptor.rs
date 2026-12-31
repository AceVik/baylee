#[test]
fn damage_to_a_dinosaur_pumps_the_raptor_but_damage_to_a_giant_does_not() {
    use super::*;
    use baylee_core::{generated::index, preset::RULES_REVISION};
    use legends_kit::{self as lk, P0};
    let raptor = index::MARAUDING_RAPTOR;
    for revision in [8, RULES_REVISION] {
        for (creature, power) in [(index::HILL_GIANT, 2), (raptor, 4)] {
            let mut e = lk::game_at(revision, SEED, &[raptor], &[], &[creature], &[]);
            let source = lk::obj(&e, P0, raptor);
            lk::float(&mut e, P0, &[(ManaColor::Red, 4)]);
            lk::cast_at(&mut e, P0, creature, &[], &[]);
            assert_eq!(pt(&e, source), (power, 3));
        }
    }
}

#[test]
fn marauding_raptor_includes_a_kindred_artifact() {
    super::legends_kit::kindred_recipient(
        baylee_core::generated::index::MARAUDING_RAPTOR,
        |ability| match ability {
            baylee_cards_dsl::AbilityDef::Triggered {
                effects:
                    [
                        baylee_cards_dsl::Effect::CaptureAffected {
                            then: [baylee_cards_dsl::Effect::ForEachRemembered { filter, .. }],
                            ..
                        },
                    ],
                ..
            } => Some(*filter),
            _ => None,
        },
    );
}
