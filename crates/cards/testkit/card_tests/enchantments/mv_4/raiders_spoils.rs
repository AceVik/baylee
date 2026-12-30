#[test]
fn raiders_spoils_includes_a_kindred_artifact() {
    super::legends_kit::kindred_recipient(
        baylee_core::generated::index::RAIDERS_SPOILS,
        |ability| match ability {
            baylee_cards_dsl::AbilityDef::Triggered {
                trigger: baylee_cards_dsl::Trigger::DealsCombatDamageToPlayer(filter),
                ..
            } => Some(*filter),
            _ => None,
        },
    );
}
