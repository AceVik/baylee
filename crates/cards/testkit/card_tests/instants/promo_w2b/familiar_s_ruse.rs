//! `cards/instants/promo_w2b/familiar_s_ruse.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn familiar_s_ruse() -> CardIndex {
    card_index("3b6d773b-e2f7-4e74-9e77-f2e0d369a31e")
}

#[test]
fn familiar_s_ruse_requires_returning_controlled_creature_and_counters_spell() {
    let mut no_creature = lk::game(
        SEED,
        &[],
        &[],
        &[familiar_s_ruse()],
        &[grizzly_bears()],
    );
    let ruse_unpayable = in_hand(&no_creature, lk::P0, familiar_s_ruse()).unwrap();
    reach_their_main_phase(&mut no_creature, lk::P0);
    lk::float(&mut no_creature, lk::P1, &[(ManaColor::Green, 2)]);
    cast_with_floating(&mut no_creature, lk::P1, grizzly_bears());
    pass_until(&mut no_creature, |e| {
        matches!(e.pending(), Pending::Priority { player, .. } if *player == lk::P0)
    });
    lk::float(&mut no_creature, lk::P0, &[(ManaColor::Blue, 2)]);
    assert!(
        !lk::castable(&no_creature, lk::P0, ruse_unpayable),
        "uncastable without a creature to return"
    );

    let mut engine = lk::game(
        SEED,
        &[llanowar_elves()],
        &[],
        &[familiar_s_ruse()],
        &[grizzly_bears()],
    );
    let elves = lk::obj(&engine, lk::P0, llanowar_elves());
    reach_their_main_phase(&mut engine, lk::P0);

    lk::float(&mut engine, lk::P1, &[(ManaColor::Green, 2)]);
    cast_with_floating(&mut engine, lk::P1, grizzly_bears());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::Priority { player, .. } if *player == lk::P0)
    });
    let spell = on_stack(&engine, grizzly_bears()).unwrap();

    lk::float(&mut engine, lk::P0, &[(ManaColor::Blue, 2)]);
    cast_with_floating(&mut engine, lk::P0, familiar_s_ruse());
    lk::aim(&mut engine, &[spell], &[]);
    let Pending::ChooseCards {
        prompt: ChoicePrompt::CostReturn,
        options,
        ..
    } = engine.pending().clone()
    else {
        panic!("expected CostReturn prompt, got {:?}", engine.pending());
    };
    assert_eq!(options, vec![elves]);
    engine
        .apply(
            lk::P0,
            PlayerAction::ChooseObjects {
                objects: vec![elves],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| at_rest(e, lk::P1));

    assert!(in_hand(&engine, lk::P0, llanowar_elves()).is_some());
    assert!(in_graveyard(&engine, lk::P1, grizzly_bears()).is_some());
    assert!(on_battlefield(&engine, lk::P1, grizzly_bears()).is_none());
}
