//! `crates/cards/sets/2016/src/kld/dovin_baan.rs`, played.
#[allow(clippy::wildcard_imports)]
use super::*;

fn card() -> CardIndex {
    card_index("5b33bfbf-e4e1-43de-9c96-ccdc2916510a")
}

#[test]
fn dovin_baan_plus_minus_and_emblem_untap_limit() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(1, &[serra_angel(), plains(), plains(), plains(), plains()])
        .hand(0, &[card()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    float_mana(&mut engine, p0, ManaColor::Blue, 2);
    float_mana(&mut engine, p0, ManaColor::White, 2);
    cast_with_floating(&mut engine, p0, card());
    pass_until(&mut engine, stack_is_empty);
    let dovin = on_battlefield(&engine, p0, card()).expect("Dovin enters");

    let angel = on_battlefield(&engine, p1, serra_angel()).expect("opp angel");
    activate(&mut engine, p0, card(), 0);
    target_objects(&mut engine, p0, &[angel]);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, angel), (1, 4));

    // Tap all 4 opponent Plains, grant emblem, and verify p1 can untap at most 2.
    cross_into_the_next_own_main(&mut engine, p0);
    assert_eq!(pt(&engine, angel), (4, 4));
    let hand_before = engine.state().zones.list(ZoneLocation::Hand(p0)).len();
    activate(&mut engine, p0, card(), 1);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().players[0].life, 22);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand_before + 1
    );

    cross_into_the_next_own_main(&mut engine, p0);
    add_loyalty(&mut engine, p0, dovin, 4);
    activate(&mut engine, p0, card(), 2);
    pass_until(&mut engine, stack_is_empty);

    let opp_lands = all_on_battlefield(&engine, p1, plains());
    assert_eq!(opp_lands.len(), 4);
    for land in &opp_lands {
        engine.dev_state_mut(p0).unwrap().set_tapped(*land, true);
    }

    reach_their_main_phase(&mut engine, p1);
    let untapped = opp_lands
        .iter()
        .filter(|&&id| !is_tapped(&engine, id))
        .count();
    assert_eq!(untapped, 2);
}
