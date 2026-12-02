//! `cards/instants/promo_w2b/dead.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn dead() -> CardIndex {
    card_index("86790a10-c564-44b7-a177-1e66ab9afe77")
}

#[test]
fn dead_deals_two_damage_to_target_creature() {
    let mut engine = lk::game(
        SEED,
        &[grizzly_bears()],
        &[grizzly_bears()],
        &[dead()],
        &[],
    );
    let my_bears = lk::obj(&engine, lk::P0, grizzly_bears());
    let their_bears = lk::obj(&engine, lk::P1, grizzly_bears());

    lk::float(&mut engine, lk::P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut engine, lk::P0, dead());
    if matches!(engine.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&engine, CastModeKind::Face(0));
        engine.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected Dead target choice");
    };
    assert!(options.contains(&my_bears) && options.contains(&their_bears));
    lk::aim(&mut engine, &[their_bears], &[]);
    lk::settle(&mut engine);

    assert!(in_graveyard(&engine, lk::P1, grizzly_bears()).is_some());
}

#[test]
fn gone_bounces_opponents_creature_and_excludes_own() {
    let mut engine = lk::game(
        SEED,
        &[grizzly_bears()],
        &[grizzly_bears()],
        &[dead()],
        &[],
    );
    let my_bears = lk::obj(&engine, lk::P0, grizzly_bears());
    let their_bears = lk::obj(&engine, lk::P1, grizzly_bears());

    lk::float(&mut engine, lk::P0, &[(ManaColor::Red, 3)]);
    cast_with_floating(&mut engine, lk::P0, dead());
    let slot = choose_cast_kind(&engine, CastModeKind::Face(1));
    engine.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected Gone target choice");
    };
    assert!(options.contains(&their_bears));
    assert!(!options.contains(&my_bears), "own creature excluded");
    lk::aim(&mut engine, &[their_bears], &[]);
    lk::settle(&mut engine);

    assert!(in_hand(&engine, lk::P1, grizzly_bears()).is_some());
}
