#[test]
fn origin_of_the_hidden_ones_includes_a_kindred_artifact() {
    super::legends_kit::kindred_recipient(
        baylee_core::generated::index::ORIGIN_OF_THE_HIDDEN_ONES,
        |ability| match ability {
            baylee_cards_dsl::AbilityDef::SagaChapter {
                chapter: 3,
                effects:
                    [
                        baylee_cards_dsl::Effect::RegisterDelayedTrigger {
                            when:
                                baylee_cards_dsl::DelayedTriggerWhen::OnTrigger {
                                    trigger: baylee_cards_dsl::Trigger::Attacks(filter),
                                    ..
                                },
                            ..
                        },
                    ],
                ..
            } => Some(*filter),
            _ => None,
        },
    );
}
