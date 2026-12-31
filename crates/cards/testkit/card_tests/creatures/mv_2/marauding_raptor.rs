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
