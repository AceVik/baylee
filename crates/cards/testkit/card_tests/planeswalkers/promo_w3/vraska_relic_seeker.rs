//! `crates/cards/sets/2017/src/pxln/vraska_relic_seeker.rs`, played.
#[allow(clippy::wildcard_imports)]
use super::*;

fn card() -> CardIndex {
    card_index("3c037103-5af0-40a8-bbbe-7f3f5958b6e9")
}

#[test]
fn vraska_relic_seeker_all_three_abilities() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(1, &[knighthood()])
        .hand(0, &[card()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    float_mana(&mut engine, p0, ManaColor::Black, 3);
    float_mana(&mut engine, p0, ManaColor::Green, 3);
    cast_with_floating(&mut engine, p0, card());
    pass_until(&mut engine, stack_is_empty);
    let vraska = on_battlefield(&engine, p0, card()).expect("Vraska enters");

    activate(&mut engine, p0, card(), 0);
    pass_until(&mut engine, stack_is_empty);
    let tokens = tokens_of(&engine, p0);
    assert_eq!(tokens.len(), 1);
    assert_eq!(pt(&engine, tokens[0]), (2, 2));
    assert!(keywords(&engine, tokens[0]).contains(KeywordSet::MENACE));

    cross_into_the_next_own_main(&mut engine, p0);
    let ench = on_battlefield(&engine, p1, knighthood()).expect("opp enchantment");
    activate(&mut engine, p0, card(), 1);
    target_objects(&mut engine, p0, &[ench]);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().object(ench).unwrap().zone, Zone::Graveyard);
    assert_eq!(tokens_of(&engine, p0).len(), 2);

    cross_into_the_next_own_main(&mut engine, p0);
    add_loyalty(&mut engine, p0, vraska, 5);
    activate(&mut engine, p0, card(), 2);
    target_player(&mut engine, p0, p1);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().players[1].life, 1);
}
