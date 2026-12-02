//! `crates/cards/sets/2018/src/c18/estrid_the_masked.rs`, played.
#[allow(clippy::wildcard_imports)]
use super::*;

fn card() -> CardIndex {
    card_index("7cf1fa2e-1572-4d9d-8e93-e49016b34458")
}

#[test]
fn estrid_the_masked_commander_mask_and_untap() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .commander(0, &[card()])
        .battlefield(0, &[sol_ring()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    float_mana(&mut engine, p0, ManaColor::Green, 1);
    float_mana(&mut engine, p0, ManaColor::White, 1);
    float_mana(&mut engine, p0, ManaColor::Blue, 2);
    let cmd = engine.state().zones.list(ZoneLocation::Command(p0))[0];
    engine
        .apply(p0, PlayerAction::CastSpell { card: cmd })
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    let ring = on_battlefield(&engine, p0, sol_ring()).expect("ring");
    activate(&mut engine, p0, card(), 1);
    target_objects(&mut engine, p0, &[ring]);
    pass_until(&mut engine, stack_is_empty);

    let tokens = tokens_of(&engine, p0);
    assert_eq!(tokens.len(), 1);
    assert!(keywords(&engine, tokens[0]).contains(KeywordSet::UMBRA_ARMOR));

    cross_into_the_next_own_main(&mut engine, p0);
    engine.dev_state_mut(p0).unwrap().set_tapped(ring, true);
    activate(&mut engine, p0, card(), 0);
    pass_until(&mut engine, stack_is_empty);
    assert!(!is_tapped(&engine, ring));
}

#[test]
fn estrid_the_masked_ultimate_mills_and_returns_enchantments() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[card(), llanowar_elves()])
        .hand(0, &[knighthood(), rancor()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let estrid = on_battlefield(&engine, p0, card()).expect("Estrid");
    add_loyalty(&mut engine, p0, estrid, 4);
    let my_knighthood = hand_to_graveyard(&mut engine, p0, knighthood());
    let my_rancor = hand_to_graveyard(&mut engine, p0, rancor());
    let lib_before = library_size(&engine, p0);

    activate(&mut engine, p0, card(), 2);
    settle_with_answers(&mut engine);
    assert_eq!(library_size(&engine, p0), lib_before - 7);
    assert_eq!(
        engine.state().object(my_knighthood).unwrap().zone,
        Zone::Battlefield
    );
    assert_eq!(
        engine.state().object(my_rancor).unwrap().zone,
        Zone::Battlefield
    );
    let elf = on_battlefield(&engine, p0, llanowar_elves()).expect("elf");
    assert_eq!(pt(&engine, elf), (3, 1));
}
