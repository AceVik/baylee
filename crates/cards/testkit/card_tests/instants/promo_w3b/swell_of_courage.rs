//! `Swell of Courage` — `{3}{W}{W}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn swell_of_courage() -> CardIndex {
    card_index("60033841-71c7-4370-a2bc-e570a5c100ea")
}

/// Oracle: "Creatures you control get +2/+2 until end of turn.
/// Reinforce X—{X}{W}{W} ({X}{W}{W}, Discard this card: Put X +1/+1 counters
/// on target creature.)"
#[test]
fn swell_of_courage_pumps_your_creatures_until_eot_and_reinforces_x_from_hand() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .hand(0, &[swell_of_courage(), swell_of_courage()])
        .battlefield(
            0,
            &[
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
                index::ELITE_VANGUARD,
            ],
        )
        .battlefield(1, &[index::GRIZZLY_BEARS])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let vanguard = on_battlefield(&engine, p0, index::ELITE_VANGUARD).unwrap();
    let bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).unwrap();

    // Activate Reinforce X from hand with 5 Plains floating -> X = 3 ({3}{W}{W}).
    tap_all_mana(&mut engine, p0);
    let card1 = in_hand(&engine, p0, swell_of_courage()).unwrap();
    let ab = partials_w1b_kit::offered(&engine, card1)[0];
    partials_w1b_kit::activate_object(&mut engine, p0, card1, ab);
    partials_w1b_kit::drive(
        &mut engine,
        |e| stack_is_empty(e) && matches!(e.pending(), Pending::Priority { .. }),
        |_, pending| match pending {
            Pending::ChooseNumber { .. } => Some(PlayerAction::ChooseNumber(3)),
            Pending::ChooseTargets { .. } => Some(PlayerAction::ChooseTargets {
                objects: vec![vanguard],
                players: vec![],
            }),
            _ => None,
        },
    );

    assert_eq!(partials_w1b_kit::zone_of(&engine, card1), Zone::Graveyard);
    assert_eq!(
        engine
            .state()
            .object(vanguard)
            .unwrap()
            .counters
            .get(CounterKind::P1P1),
        3
    );
    assert_eq!(
        pt(&engine, vanguard),
        (5, 4),
        "2/1 + three +1/+1 counters = 5/4"
    );

    // Next own turn: cast second Swell of Courage for {3}{W}{W} (+2/+2 until EOT).
    partials_w1b_kit::walk_to_next_own_main(&mut engine, p0);
    cast_from_hand(&mut engine, p0, swell_of_courage());
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, vanguard), (7, 6), "5/4 + 2/2 = 7/6 until EOT");
    assert_eq!(pt(&engine, bears), (2, 2), "opponent's creature unaffected");

    // EOT removes the +2/+2 pump, leaving the permanent +1/+1 counters intact.
    reach_their_main_phase(&mut engine, p1);
    assert_eq!(pt(&engine, vanguard), (5, 4));
}
