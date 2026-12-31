#[test]
fn tajuru_paragon_includes_a_kindred_artifact() {
    super::legends_kit::kindred_recipient(
        baylee_core::generated::index::TAJURU_PARAGON,
        |ability| match ability {
            baylee_cards_dsl::AbilityDef::Triggered {
                effects: [baylee_cards_dsl::Effect::PeekAndReveal { filter, .. }],
                ..
            } => Some(*filter),
            _ => None,
        },
    );
}
