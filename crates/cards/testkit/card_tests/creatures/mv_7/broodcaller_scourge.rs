#[test]
fn broodcaller_scourge_includes_a_kindred_artifact() {
    super::legends_kit::kindred_recipient(
        baylee_core::generated::index::BROODCALLER_SCOURGE,
        |ability| match ability {
            baylee_cards_dsl::AbilityDef::Triggered {
                trigger: baylee_cards_dsl::Trigger::OneOrMoreDealCombatDamageToPlayer(filter),
                ..
            } => Some(*filter),
            _ => None,
        },
    );
}
