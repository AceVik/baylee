//! `cards/creatures/promo_w3/spark_elemental.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn spark_elemental() -> CardIndex {
    card_index("50608b7e-b6b2-40ca-91ec-db3e03dbb1af")
}

/// Spark Elemental ({R} 3/1 Trample Haste Elemental):
/// "At the beginning of the end step, sacrifice this creature."
#[test]
fn spark_elemental_tramples_with_haste_the_turn_it_enters() {
    let mut e = lk::game(SEED, &[], &[llanowar_elves()], &[spark_elemental()], &[]);
    let opp_elf = lk::obj(&e, lk::P1, llanowar_elves());

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, lk::P0, spark_elemental());
    lk::settle(&mut e);

    let spark = lk::obj(&e, lk::P0, spark_elemental());
    assert_eq!(pt(&e, spark), (3, 1));
    assert!(keywords(&e, spark).contains(KeywordSet::TRAMPLE));
    assert!(keywords(&e, spark).contains(KeywordSet::HASTE));

    let _offer = lk::attack(&mut e, &[spark]);
    lk::block(&mut e, &[(opp_elf, spark)]);
    lk::through_combat(&mut e);

    assert_eq!(lk::zone_of(&e, opp_elf), Zone::Graveyard);
    assert_eq!(
        lk::life(&e, lk::P1),
        18,
        "2 excess damage trampled over 1/1"
    );
}

#[test]
fn spark_elemental_is_sacrificed_at_beginning_of_end_step() {
    let mut e = lk::game_now(SEED, &[], &[], &[spark_elemental()], &[]);
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, lk::P0, spark_elemental());
    lk::settle(&mut e);
    let spark = lk::obj(&e, lk::P0, spark_elemental());

    let _offer = lk::attack(&mut e, &[spark]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 17);
    assert_eq!(lk::zone_of(&e, spark), Zone::Battlefield);

    // There is nothing to choose: it is this creature or nothing.
    pass_until(&mut e, |e| e.state().turn.active == lk::P1);
    assert_eq!(lk::zone_of(&e, spark), Zone::Graveyard);
}

/// `COMPAT(rules_revision 6)`: a game below it asks which one to sacrifice.
#[test]
fn spark_elemental_is_asked_for_in_an_older_game() {
    let mut e = lk::game_at(5, SEED, &[], &[], &[spark_elemental()], &[]);
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, lk::P0, spark_elemental());
    lk::settle(&mut e);
    let spark = lk::obj(&e, lk::P0, spark_elemental());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards { options, .. } = e.pending().clone() else {
        unreachable!();
    };
    assert_eq!(options, vec![spark]);
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![spark],
        },
    )
    .unwrap();
    assert_eq!(lk::zone_of(&e, spark), Zone::Graveyard);
}

/// CR 400.7: exiled and returned above its own trigger, it is a new creature,
/// which came after the end step had begun and stays until the next one.
#[test]
fn spark_elemental_that_came_back_is_not_the_one_to_sacrifice() {
    let cloudshift = card_index("6879f5ce-7a1b-4606-bad1-885779b0d456");
    let mut e = lk::game_now(SEED, &[], &[], &[spark_elemental(), cloudshift], &[]);
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, lk::P0, spark_elemental());
    lk::settle(&mut e);
    let spark = lk::obj(&e, lk::P0, spark_elemental());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::Priority { player, .. } if *player == lk::P0)
            && e.state().turn.step == baylee_engine::turn::Step::End
            && !stack_is_empty(e)
    });
    lk::float(&mut e, lk::P0, &[(ManaColor::White, 1)]);
    lk::cast_at(&mut e, lk::P0, cloudshift, &[spark], &[]);
    assert_eq!(lk::zone_of(&e, spark), Zone::Battlefield);
    pass_until(&mut e, |e| e.state().turn.active == lk::P1);
    assert_eq!(lk::zone_of(&e, spark), Zone::Battlefield);
    pass_until(&mut e, |e| e.state().turn.active == lk::P0);
    assert_eq!(
        lk::zone_of(&e, spark),
        Zone::Graveyard,
        "each player's end step asks for it"
    );
}
