//! `Choking Fumes` — `{2}{W}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn choking_fumes() -> CardIndex {
    card_index("51bd7bc4-12cd-434e-8691-3123a018e634")
}

/// Oracle: "Put a -1/-1 counter on each attacking creature."
#[test]
fn choking_fumes_places_minus_counter_only_on_attacking_creatures() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .hand(0, &[choking_fumes()])
        .battlefield(0, &[plains(), plains(), plains()])
        .battlefield(
            1,
            &[
                index::ELITE_VANGUARD,
                index::HILL_GIANT,
                index::GRIZZLY_BEARS,
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // P1 attacks with Elite Vanguard (2/1) and Hill Giant (3/3), leaving Grizzly Bears back.
    pass_until(&mut engine, |e| {
        e.state().turn.active == p1 && matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    let vanguard = on_battlefield(&engine, p1, index::ELITE_VANGUARD).unwrap();
    let giant = on_battlefield(&engine, p1, index::HILL_GIANT).unwrap();
    let bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).unwrap();
    engine
        .apply(
            p1,
            PlayerAction::DeclareAttackers {
                attackers: vec![
                    (vanguard, Defender::Player(p0)),
                    (giant, Defender::Player(p0)),
                ],
            },
        )
        .unwrap();

    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == p0),
    );
    cast_from_hand(&mut engine, p0, choking_fumes());
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        partials_w1b_kit::zone_of(&engine, vanguard),
        Zone::Graveyard,
        "attacking 2/1 died to -1/-1 counter"
    );
    assert_eq!(pt(&engine, giant), (2, 2), "attacking 3/3 becomes 2/2");
    assert_eq!(
        engine
            .state()
            .object(giant)
            .unwrap()
            .counters
            .get(CounterKind::M1M1),
        1
    );
    assert_eq!(
        pt(&engine, bears),
        (2, 2),
        "non-attacking Grizzly Bears got no -1/-1 counter"
    );
    assert_eq!(
        engine
            .state()
            .object(bears)
            .unwrap()
            .counters
            .get(CounterKind::M1M1),
        0
    );
}
