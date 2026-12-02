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
    let mut e = lk::game(SEED, &[], &[], &[spark_elemental()], &[]);
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, lk::P0, spark_elemental());
    lk::settle(&mut e);
    let spark = lk::obj(&e, lk::P0, spark_elemental());

    let _offer = lk::attack(&mut e, &[spark]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 17);
    assert_eq!(lk::zone_of(&e, spark), Zone::Battlefield);

    // At the beginning of the end step, SacrificeFilter prompts to sacrifice Spark Elemental.
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player, options, ..
    } = e.pending().clone()
    else {
        unreachable!();
    };
    assert_eq!(options, vec![spark]);
    e.apply(
        player,
        PlayerAction::ChooseObjects {
            objects: vec![spark],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert_eq!(lk::zone_of(&e, spark), Zone::Graveyard);
}
