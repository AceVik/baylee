#[test]
fn nazgul_includes_a_kindred_artifact() {
    super::legends_kit::kindred_recipient(baylee_core::generated::index::NAZGUL, |ability| {
        match ability {
            baylee_cards_dsl::AbilityDef::Triggered {
                effects: [baylee_cards_dsl::Effect::AddCounterFilter { filter, .. }],
                ..
            } => Some(*filter),
            _ => None,
        }
    });
}
