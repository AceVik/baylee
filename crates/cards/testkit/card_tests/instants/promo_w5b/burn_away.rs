//! `Burn Away` — `{4}{R}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn burn_away() -> CardIndex {
    card_index("65dcad6b-9a87-4313-bc71-682e1de262d0")
}

/// Oracle: "Burn Away deals 6 damage to target creature. When that creature dies this turn, exile its controller's graveyard."
#[test]
fn burn_away_kills_creature_and_exiles_its_controllers_graveyard() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .hand(0, &[burn_away()])
        .battlefield(
            0,
            &[mountain(), mountain(), mountain(), mountain(), mountain()],
        )
        .battlefield(1, &[index::CRAW_WURM])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    seed_graveyard(&mut engine, p0, 1);
    seed_graveyard(&mut engine, p1, 2);
    let p1_seeded = partials_w1b_kit::graveyard_of(&engine, p1);
    let wurm = on_battlefield(&engine, p1, index::CRAW_WURM).unwrap();

    cast_from_hand(&mut engine, p0, burn_away());
    aim_at(&mut engine, p0, wurm);
    pass_until(&mut engine, stack_is_empty);

    assert!(partials_w1b_kit::graveyard_of(&engine, p1).is_empty());
    assert_eq!(partials_w1b_kit::zone_of(&engine, wurm), Zone::Exile);
    for id in p1_seeded {
        assert_eq!(partials_w1b_kit::zone_of(&engine, id), Zone::Exile);
    }
    assert_eq!(partials_w1b_kit::graveyard_of(&engine, p0).len(), 2);
}

#[test]
fn burn_away_does_not_exile_graveyard_when_target_survives() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .hand(0, &[burn_away()])
        .battlefield(
            0,
            &[mountain(), mountain(), mountain(), mountain(), mountain()],
        )
        .battlefield(1, &[index::DARKSTEEL_GARGOYLE])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    seed_graveyard(&mut engine, p1, 2);
    let gargoyle = on_battlefield(&engine, p1, index::DARKSTEEL_GARGOYLE).unwrap();

    cast_from_hand(&mut engine, p0, burn_away());
    aim_at(&mut engine, p0, gargoyle);
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, p1, index::DARKSTEEL_GARGOYLE).is_some());
    assert_eq!(partials_w1b_kit::damage_on(&engine, gargoyle), 6);
    assert_eq!(partials_w1b_kit::graveyard_of(&engine, p1).len(), 2);
}
