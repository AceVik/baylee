//! Behavioral test for `cards/enchantments/auras/mv_5/fool_s_demise.rs`.

#[allow(clippy::wildcard_imports)]
use super::*;

fn fool_s_demise() -> CardIndex {
    card_index("d719b761-a35d-4cec-b3fe-f0fc64278677")
}

#[test]
fn fool_s_demise_steals_enchanted_creature_on_death_and_returns_itself_to_hand() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .battlefield(0, &[island(), island(), island(), island(), island()])
        .hand(0, &[fool_s_demise()])
        .battlefield(1, &[serra_angel()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let opp_angel = on_battlefield(&engine, p1, serra_angel()).unwrap();
    cast_aura_on(&mut engine, p0, fool_s_demise(), opp_angel);

    bury(&mut engine, &[opp_angel]);
    pass_until(&mut engine, stack_is_empty);

    let stolen = on_battlefield(&engine, p0, serra_angel())
        .expect("enchanted creature returned under Fool's Demise controller's control");
    assert_eq!(engine.state().object(stolen).unwrap().owner, p1);
    assert!(
        in_hand(&engine, p0, fool_s_demise()).is_some(),
        "Fool's Demise returned from graveyard to owner's hand"
    );
}
