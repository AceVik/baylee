#[allow(clippy::wildcard_imports)]
use super::*;

#[test]
fn cleansing_meditation_threshold_returns_all_destroyed_cards_you_own_under_your_control() {
    let mut e = prepared(
        &[index::CLEANSING_MEDITATION],
        &[index::ZOMBIE_INFESTATION],
        &[index::FROZEN_AETHER],
    );
    let my_ench = on_battlefield(&e, P0, index::ZOMBIE_INFESTATION).unwrap();
    let shared_ench = on_battlefield(&e, P1, index::FROZEN_AETHER).unwrap();
    // P0 owns Frozen Aether, P1 currently controls it.
    e.dev_state_mut(P0)
        .unwrap()
        .object_mut(shared_ench)
        .unwrap()
        .owner = P0;
    seed_graveyard(&mut e, P0, 7);
    cast_from_hand(&mut e, P0, index::CLEANSING_MEDITATION);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(kit2::zone_of(&e, my_ench), Zone::Battlefield);
    assert_eq!(kit1::controller_of(&e, my_ench), P0);
    assert_eq!(kit2::zone_of(&e, shared_ench), Zone::Battlefield);
    assert_eq!(
        kit1::controller_of(&e, shared_ench),
        P0,
        "opponent-controlled enchantment owned by you returns under your control"
    );
}

#[test]
fn cleansing_meditation_without_threshold_does_not_return_enchantments() {
    let mut e = prepared(&[index::CLEANSING_MEDITATION], &[index::FROZEN_AETHER], &[]);
    let ench = on_battlefield(&e, P0, index::FROZEN_AETHER).unwrap();
    cast_from_hand(&mut e, P0, index::CLEANSING_MEDITATION);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(kit2::zone_of(&e, ench), Zone::Graveyard);
}

#[test]
fn copy_enchantment_cannot_copy_an_enchantment_returning_with_it() {
    use legends_kit as lk;
    for revision in [8, baylee_core::preset::RULES_REVISION] {
        let mut e = lk::game_at_with(
            revision,
            SEED,
            &[index::GLORIOUS_ANTHEM, index::COPY_ENCHANTMENT],
            &[],
            &[index::CLEANSING_MEDITATION],
            &[],
            lk::decline_optional_target,
        );
        let anthem = lk::obj(&e, P0, index::GLORIOUS_ANTHEM);
        seed_graveyard(&mut e, P0, 7);
        lk::float(&mut e, P0, &[(ManaColor::White, 3)]);
        lk::cast_until_asked(&mut e, P0, index::CLEANSING_MEDITATION);
        if revision == 8 {
            assert!(matches!(e.pending(),Pending::ChooseTargets{options,..} if options==&[anthem]));
        } else {
            assert!(matches!(
                e.pending(),
                Pending::ChooseCards {
                    prompt: ChoicePrompt::EntryOrder,
                    ..
                }
            ));
            lk::choose(&mut e, &[anthem]);
            lk::settle(&mut e);
            assert_eq!(lk::obj(&e, P0, index::GLORIOUS_ANTHEM), anthem);
            assert!(on_battlefield(&e, P0, index::COPY_ENCHANTMENT).is_some());
        }
    }
}
