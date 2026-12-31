//! `crates/cards/sets/2017/src/xln/huatli_dinosaur_knight.rs`, played.
#[allow(clippy::wildcard_imports)]
use super::*;

fn card() -> CardIndex {
    card_index("04aa210a-235f-4e07-87d1-0d28cdf6888b")
}

fn dinosaur() -> CardIndex {
    card_index("745be03c-69dc-4239-a5e7-38587b56eac0")
}

#[test]
fn huatli_dinosaur_knight_all_three_abilities() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[dinosaur()])
        .battlefield(1, &[serra_angel()])
        .hand(0, &[card()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    float_mana(&mut engine, p0, ManaColor::Red, 3);
    float_mana(&mut engine, p0, ManaColor::White, 3);
    cast_with_floating(&mut engine, p0, card());
    pass_until(&mut engine, stack_is_empty);

    let huatli = on_battlefield(&engine, p0, card()).expect("Huatli enters");
    let dino = on_battlefield(&engine, p0, dinosaur()).expect("dino");
    activate(&mut engine, p0, card(), 0);
    target_objects(&mut engine, p0, &[dino]);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, dino, CounterKind::P1P1), 2);
    assert_eq!(pt(&engine, dino), (11, 11));

    cross_into_the_next_own_main(&mut engine, p0);
    let angel = on_battlefield(&engine, p1, serra_angel()).expect("opp angel");
    activate(&mut engine, p0, card(), 1);
    target_objects(&mut engine, p0, &[dino]);
    target_objects(&mut engine, p0, &[angel]);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().object(angel).unwrap().zone, Zone::Graveyard);

    cross_into_the_next_own_main(&mut engine, p0);
    add_loyalty(&mut engine, p0, huatli, 4);
    activate(&mut engine, p0, card(), 2);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, dino), (15, 15));
}

#[test]
fn huatli_dinosaur_knight_includes_a_kindred_artifact() {
    #[allow(clippy::wildcard_imports)]
    use super::*;
    use baylee_core::generated::index;
    use legends_kit::{self as lk, P0};
    let card = index::HUATLI_DINOSAUR_KNIGHT;
    let core = index::FIRDOCH_CORE;
    let mut e = lk::game_now(SEED, &[card, core], &[], &[], &[]);

    let target = lk::obj(&e, P0, core);
    lk::use_ability(&mut e, P0, card, 0, &[target], &[]);
    assert_eq!(
        counters_on(&e, target, baylee_cards_dsl::CounterKind::P1P1),
        2
    );
}
