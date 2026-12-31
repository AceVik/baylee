#[test]
fn the_third_chapter_draws_for_the_largest_mutant_only() {
    use super::*;
    use baylee_core::{generated::index, preset::RULES_REVISION};
    use legends_kit::{self as lk, P0, P1};
    let card = index::VAULT_87_FORCED_EVOLUTION;
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[index::HILL_GIANT, index::GRIZZLY_BEARS, index::FIRDOCH_CORE],
            &[],
            &[card],
            &[],
        );
        let bear = lk::obj(&e, P0, index::GRIZZLY_BEARS);
        lk::float(&mut e, P0, &[(ManaColor::Green, 4), (ManaColor::Blue, 1)]);
        lk::cast_until_asked(&mut e, P0, card);
        lk::aim(&mut e, &[bear], &[]);
        lk::settle(&mut e);
        lk::next_main(&mut e, P1);
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseTargets { .. })
        });
        lk::aim(&mut e, &[bear], &[]);
        lk::settle(&mut e);
        let before = lk::cards_in_hand(&e, P0);
        lk::next_main(&mut e, P1);
        lk::next_main(&mut e, P0);
        lk::settle(&mut e);
        assert_eq!(lk::cards_in_hand(&e, P0), before + 1 + 3);
    }
}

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
