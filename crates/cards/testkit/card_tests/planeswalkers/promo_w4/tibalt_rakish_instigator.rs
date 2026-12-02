//! `crates/cards/sets/2019/src/pwar/tibalt_rakish_instigator.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn tibalt_rakish_instigator() -> CardIndex {
    card_index("0b768f8f-2213-45b9-bced-8fb1bbb441c3")
}

#[test]
fn tibalt_stops_opponent_lifegain_and_devil_deals_death_damage() {
    let (mut e, p0, p1) = pw_start(
        Duel::new(SEED, mountain())
            .battlefield(0, &[tibalt_rakish_instigator()])
            .battlefield(1, &[gray_ogre()])
            .hand(0, &[lightning_bolt()])
            .hand(1, &[swords_to_plowshares()]),
    );
    let tibalt = on_battlefield(&e, p0, tibalt_rakish_instigator()).expect("Tibalt");
    let foe_ogre = on_battlefield(&e, p1, gray_ogre()).expect("opp Ogre");

    activate(&mut e, p0, tibalt_rakish_instigator(), 1);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(counters_on(&e, tibalt, CounterKind::Loyalty), 3);
    let devil = tokens_of(&e, p0)[0];
    assert_eq!(pt(&e, devil), (1, 1));

    float_all_mana(&mut e, p0, 2);
    cast_with_floating(&mut e, p0, lightning_bolt());
    choose_targets(&mut e, p0, vec![devil], vec![]);
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseTargets { .. })
    });
    choose_targets(&mut e, p0, vec![], vec![p1]);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(e.state().players[1].life, 19);

    reach_their_main_phase(&mut e, p1);
    float_all_mana(&mut e, p1, 2);
    cast_with_floating(&mut e, p1, swords_to_plowshares());
    choose_targets(&mut e, p1, vec![foe_ogre], vec![]);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(
        e.state().object(foe_ogre).expect("exiled").zone,
        Zone::Exile
    );
    assert_eq!(e.state().players[1].life, 19);
}
