//! `crates/cards/sets/2020/src/m21/liliana_death_mage.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn liliana_death_mage() -> CardIndex {
    card_index("d654dd73-763d-4dfb-a30f-a058fd7f27a6")
}

#[test]
fn liliana_death_mage_raises_kills_and_drains_for_opponent_graveyard() {
    let (mut e, p0, p1) = pw_start(
        Duel::new(SEED, swamp())
            .battlefield(0, &[liliana_death_mage()])
            .battlefield(1, &[serra_angel()])
            .hand(0, &[gray_ogre()])
            .hand(1, &[arrogant_vampire(), llanowar_elves()]),
    );
    let liliana = on_battlefield(&e, p0, liliana_death_mage()).expect("Liliana");
    let foe_angel = on_battlefield(&e, p1, serra_angel()).expect("opp Angel");
    let dead_ogre = hand_to_graveyard(&mut e, p0, gray_ogre());
    let _ = hand_to_graveyard(&mut e, p1, arrogant_vampire());
    let _ = hand_to_graveyard(&mut e, p1, llanowar_elves());

    activate(&mut e, p0, liliana_death_mage(), 0);
    choose_targets(&mut e, p0, vec![dead_ogre], vec![]);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(counters_on(&e, liliana, CounterKind::Loyalty), 5);
    assert_eq!(e.state().object(dead_ogre).expect("Ogre").zone, Zone::Hand);

    cross_turn(&mut e, p0, p1);
    activate(&mut e, p0, liliana_death_mage(), 1);
    choose_targets(&mut e, p0, vec![foe_angel], vec![]);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(counters_on(&e, liliana, CounterKind::Loyalty), 2);
    assert_eq!(
        e.state().object(foe_angel).expect("dead Angel").zone,
        Zone::Graveyard
    );
    assert_eq!(e.state().players[1].life, 18);

    set_loyalty(&mut e, p0, liliana, 7);
    cross_turn(&mut e, p0, p1);
    activate(&mut e, p0, liliana_death_mage(), 2);
    e.apply(p0, PlayerAction::ChoosePlayer(p1)).unwrap();
    pass_until(&mut e, stack_is_empty);
    assert_eq!(e.state().players[1].life, 12);
}
