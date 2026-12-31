#[test]
fn vault_87_forced_evolution_includes_a_kindred_artifact() {
    super::legends_kit::kindred_recipient(
        baylee_core::generated::index::VAULT_87_FORCED_EVOLUTION,
        |ability| match ability {
            baylee_cards_dsl::AbilityDef::SagaChapter {
                chapter: 3,
                effects:
                    [
                        baylee_cards_dsl::Effect::DrawCards {
                            amount: baylee_cards_dsl::Amount::GreatestPowerAmong(filter),
                            ..
                        },
                    ],
                ..
            } => Some(*filter),
            _ => None,
        },
    );
}
