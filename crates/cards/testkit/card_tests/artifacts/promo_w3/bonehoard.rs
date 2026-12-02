#[allow(clippy::wildcard_imports)]
use super::*;

fn bonehoard() -> CardIndex {
    card_index("83c69c05-173d-4c1b-9541-1dde474fef5f")
}

#[test]
fn bonehoard_scales_with_all_graveyard_creatures_and_living_weapon_survives() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
                llanowar_elves(),
            ],
        )
        .hand(0, &[bonehoard(), gray_ogre()])
        .hand(1, &[hill_giant(), lightning_bolt()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let _ = hand_to_graveyard(&mut engine, p0, gray_ogre());
    let _ = hand_to_graveyard(&mut engine, p1, hill_giant());
    let _ = hand_to_graveyard(&mut engine, p1, lightning_bolt());

    let forests = all_on_battlefield(&engine, p0, forest());
    for land in &forests[..4] {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: *land })
            .unwrap();
    }
    cast_with_floating(&mut engine, p0, bonehoard());
    pass_until(&mut engine, stack_is_empty);

    // Living weapon Germ gets +2/+2 for the 2 creature cards (ignores Lightning Bolt).
    let germs = tokens_of(&engine, p0);
    assert_eq!(germs.len(), 1);
    assert_eq!(pt(&engine, germs[0]), (2, 2));

    // Equip {2} onto Llanowar Elves -> Elves becomes 3/3 and 0/0 Germ dies (putting 3rd creature in? Tokens vanish, so stays +2/+2).
    let elves = on_battlefield(&engine, p0, llanowar_elves()).unwrap();
    for land in &forests[4..6] {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: *land })
            .unwrap();
    }
    activate(&mut engine, p0, bonehoard(), 1);
    let _ = aim_at(&mut engine, p0, elves);
    pass_until(&mut engine, stack_is_empty);

    assert!(tokens_of(&engine, p0).is_empty());
    assert_eq!(pt(&engine, elves), (3, 3));
}

#[test]
fn bonehoard_with_no_graveyard_creatures_loses_zero_zero_germ() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[forest(), forest(), forest(), forest()])
        .hand(0, &[bonehoard()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    cast_from_hand(&mut engine, p0, bonehoard());
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, p0, bonehoard()).is_some());
    assert!(tokens_of(&engine, p0).is_empty());
}
