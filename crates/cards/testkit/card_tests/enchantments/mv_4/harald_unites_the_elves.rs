#[test]
fn harald_unites_the_elves_includes_a_kindred_artifact() {
    super::legends_kit::kindred_recipient(
        baylee_core::generated::index::HARALD_UNITES_THE_ELVES,
        |ability| match ability {
            baylee_cards_dsl::AbilityDef::SagaChapter {
                chapter: 2,
                effects: [baylee_cards_dsl::Effect::AddCounterFilter { filter, .. }],
                ..
            } => Some(*filter),
            _ => None,
        },
    );
}
