#[test]
fn hamlet_captain_includes_a_kindred_artifact() {
    super::legends_kit::kindred_recipient(
        baylee_core::generated::index::HAMLET_CAPTAIN,
        |ability| match ability {
            baylee_cards_dsl::AbilityDef::Triggered {
                trigger: baylee_cards_dsl::Trigger::Attacks(_),
                effects: [baylee_cards_dsl::Effect::PumpFilter { filter, .. }],
                ..
            } => Some(*filter),
            _ => None,
        },
    );
}
