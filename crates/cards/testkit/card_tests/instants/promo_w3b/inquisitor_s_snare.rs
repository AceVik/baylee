//! `Inquisitor's Snare` — `{1}{W}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn inquisitor_s_snare() -> CardIndex {
    card_index("55e3dfcb-0999-401a-ae59-9804e12f4cfe")
}

/// Oracle: "Prevent all damage target attacking or blocking creature would deal this turn.
/// If that creature is black or red, destroy it."
#[test]
fn inquisitor_s_snare_prevents_damage_from_non_br_attacker_and_destroys_black_or_red_one() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .hand(0, &[inquisitor_s_snare(), inquisitor_s_snare()])
        .battlefield(
            0,
            &[
                plains(),
                plains(),
                plains(),
                plains(),
                index::ELITE_VANGUARD,
            ],
        )
        .battlefield(
            1,
            &[
                index::GRIZZLY_BEARS,
                index::HILL_GIANT,
                index::SAVANNAH_LIONS,
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // Move to P1's combat. P1 attacks with green Grizzly Bears (2/2) and red Hill Giant (3/3),
    // leaving white Savannah Lions back at home.
    pass_until(&mut engine, |e| {
        e.state().turn.active == p1 && matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    let bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).unwrap();
    let giant = on_battlefield(&engine, p1, index::HILL_GIANT).unwrap();
    let lions = on_battlefield(&engine, p1, index::SAVANNAH_LIONS).unwrap();
    let vanguard = on_battlefield(&engine, p0, index::ELITE_VANGUARD).unwrap();

    engine
        .apply(
            p1,
            PlayerAction::DeclareAttackers {
                attackers: vec![(bears, Defender::Player(p0)), (giant, Defender::Player(p0))],
            },
        )
        .unwrap();

    // P0 blocks Grizzly Bears (2/2) with Elite Vanguard (2/1).
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::DeclareBlockers {
                blockers: vec![(vanguard, bears)],
            },
        )
        .unwrap();

    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == p0),
    );

    // Cast first Snare targeting green Grizzly Bears: prevents its 2 damage, does NOT destroy it.
    cast_from_hand(&mut engine, p0, inquisitor_s_snare());
    let options = aim_at(&mut engine, p0, bears);
    assert!(options.contains(&bears));
    assert!(options.contains(&giant));
    assert!(options.contains(&vanguard), "blocking creature is legal");
    assert!(
        !options.contains(&lions),
        "non-attacking, non-blocking creature cannot be targeted"
    );
    pass_until(&mut engine, stack_is_empty);

    // Cast second Snare targeting red Hill Giant: destroys it directly.
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == p0),
    );
    cast_from_hand(&mut engine, p0, inquisitor_s_snare());
    aim_at(&mut engine, p0, giant);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        partials_w1b_kit::zone_of(&engine, giant),
        Zone::Graveyard,
        "red Hill Giant was destroyed"
    );

    // Finish combat: Elite Vanguard deals 2 damage to kill Grizzly Bears while taking 0 damage.
    pass_until(&mut engine, |e| e.state().turn.phase == Phase::SecondMain);
    assert_eq!(
        partials_w1b_kit::zone_of(&engine, vanguard),
        Zone::Battlefield,
        "Elite Vanguard survived because Grizzly Bears' damage was prevented"
    );
    assert_eq!(partials_w1b_kit::zone_of(&engine, bears), Zone::Graveyard);
    assert_eq!(life_of(&engine, p0), 20);
}
