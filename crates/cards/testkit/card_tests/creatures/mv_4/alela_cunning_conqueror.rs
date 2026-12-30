#[test]
fn alela_cunning_conqueror_includes_a_kindred_artifact() {
    super::legends_kit::kindred_recipient(
        baylee_core::generated::index::ALELA_CUNNING_CONQUEROR,
        |ability| match ability {
            baylee_cards_dsl::AbilityDef::Triggered {
                trigger: baylee_cards_dsl::Trigger::OneOrMoreDealCombatDamageToPlayer(filter),
                ..
            } => Some(*filter),
            _ => None,
        },
    );
}
