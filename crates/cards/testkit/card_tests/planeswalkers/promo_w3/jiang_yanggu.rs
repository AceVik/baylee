//! `crates/cards/sets/2018/src/gs1/jiang_yanggu.rs`, played.
#[allow(clippy::wildcard_imports)]
use super::*;

fn card() -> CardIndex {
    card_index("b15c8f43-685d-4901-9cad-47bc6dc6346f")
}

#[test]
fn jiang_yanggu_all_three_abilities() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[llanowar_elves(), forest(), forest(), forest()])
        .hand(0, &[card()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    float_mana(&mut engine, p0, ManaColor::Green, 5);
    cast_with_floating(&mut engine, p0, card());
    pass_until(&mut engine, stack_is_empty);
    let jiang = on_battlefield(&engine, p0, card()).expect("Jiang enters");

    let elf = on_battlefield(&engine, p0, llanowar_elves()).expect("elf");
    activate(&mut engine, p0, card(), 0);
    target_objects(&mut engine, p0, &[elf]);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, elf), (3, 3));

    cross_into_the_next_own_main(&mut engine, p0);
    activate(&mut engine, p0, card(), 1);
    pass_until(&mut engine, stack_is_empty);
    let tokens = tokens_of(&engine, p0);
    assert_eq!(tokens.len(), 1);
    assert_eq!(pt(&engine, tokens[0]), (3, 3));

    // Activating -1 while controlling Mowu creates no additional Mowu token.
    cross_into_the_next_own_main(&mut engine, p0);
    activate(&mut engine, p0, card(), 1);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(tokens_of(&engine, p0).len(), 1);

    cross_into_the_next_own_main(&mut engine, p0);
    add_loyalty(&mut engine, p0, jiang, 2);
    activate(&mut engine, p0, card(), 2);
    target_objects(&mut engine, p0, &[elf]);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, elf), (4, 4));
    assert!(keywords(&engine, elf).contains(KeywordSet::TRAMPLE));
}
