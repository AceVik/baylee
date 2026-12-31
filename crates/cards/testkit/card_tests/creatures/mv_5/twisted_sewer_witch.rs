#[test]
fn twisted_sewer_witch_includes_a_kindred_artifact() {
    super::legends_kit::kindred_recipient(
        baylee_core::generated::index::TWISTED_SEWER_WITCH,
        |ability| match ability {
            baylee_cards_dsl::AbilityDef::Triggered {
                effects:
                    [
                        ..,
                        baylee_cards_dsl::Effect::RepeatEachObject { filter, .. },
                    ],
                ..
            } => Some(*filter),
            _ => None,
        },
    );
}
