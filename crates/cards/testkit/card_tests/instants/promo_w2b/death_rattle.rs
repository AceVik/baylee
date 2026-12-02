//! `cards/instants/promo_w2b/death_rattle.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};

fn death_rattle() -> CardIndex {
    card_index("ae327976-1026-4318-8846-f6b0cac373a7")
}

#[test]
fn death_rattle_delves_and_destroys_nongreen_creature_only() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[grizzly_bears(), scathe_zombies()],
        &[
            death_rattle(),
            forest(),
            forest(),
            forest(),
            forest(),
            forest(),
        ],
        &[],
    );
    let mut delved = Vec::new();
    for _ in 0..5 {
        delved.push(hand_to_graveyard(&mut engine, lk::P0, forest()));
    }
    let bears = lk::obj(&engine, lk::P1, grizzly_bears());
    let zombie = lk::obj(&engine, lk::P1, scathe_zombies());

    lk::float(&mut engine, lk::P0, &[(ManaColor::Black, 1)]);
    cast_with_floating(&mut engine, lk::P0, death_rattle());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!(
            "expected nongreen creature target choice, got {:?}",
            engine.pending()
        );
    };
    assert!(options.contains(&zombie));
    assert!(!options.contains(&bears), "green creature excluded");
    lk::aim(&mut engine, &[zombie], &[]);

    let Pending::ChooseCards {
        prompt: ChoicePrompt::Delve,
        options,
        ..
    } = engine.pending().clone()
    else {
        panic!("expected Delve prompt, got {:?}", engine.pending());
    };
    assert_eq!(options.len(), 5);
    engine
        .apply(lk::P0, PlayerAction::ChooseObjects { objects: options })
        .unwrap();
    lk::settle(&mut engine);

    assert!(in_graveyard(&engine, lk::P1, scathe_zombies()).is_some());
    for id in delved {
        assert_eq!(kit::zone_of(&engine, id), Zone::Exile);
    }
}
