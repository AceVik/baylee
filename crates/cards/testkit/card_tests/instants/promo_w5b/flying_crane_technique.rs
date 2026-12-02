//! `Flying Crane Technique` — `{3}{U}{R}{W}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn flying_crane_technique() -> CardIndex {
    card_index("44cf99b0-8a5e-4df9-abc5-552f8b838c56")
}

/// Oracle: "Untap all creatures you control. They gain flying and double strike until end of turn."
#[test]
fn flying_crane_technique_untaps_attackers_and_grants_flying_double_strike_until_eot() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .hand(0, &[flying_crane_technique()])
        .battlefield(
            0,
            &[
                island(),
                island(),
                island(),
                mountain(),
                plains(),
                plains(),
                index::GRIZZLY_BEARS,
                index::ELITE_VANGUARD,
            ],
        )
        .battlefield(1, &[index::SCATHE_ZOMBIES])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, index::GRIZZLY_BEARS).unwrap();
    let vanguard = on_battlefield(&engine, p0, index::ELITE_VANGUARD).unwrap();
    let opp_zombie = on_battlefield(&engine, p1, index::SCATHE_ZOMBIES).unwrap();

    partials_w1b_kit::declare_attack(&mut engine, &[bears, vanguard], p1);
    assert!(is_tapped(&engine, bears) && is_tapped(&engine, vanguard));

    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == p0),
    );
    cast_from_hand(&mut engine, p0, flying_crane_technique());
    pass_until(&mut engine, stack_is_empty);

    assert!(!is_tapped(&engine, bears) && !is_tapped(&engine, vanguard));
    assert!(keywords(&engine, bears).contains(KeywordSet::FLYING));
    assert!(keywords(&engine, bears).contains(KeywordSet::DOUBLE_STRIKE));
    assert!(keywords(&engine, vanguard).contains(KeywordSet::FLYING));
    assert!(keywords(&engine, vanguard).contains(KeywordSet::DOUBLE_STRIKE));
    assert!(!keywords(&engine, opp_zombie).contains(KeywordSet::FLYING));
    assert!(!keywords(&engine, opp_zombie).contains(KeywordSet::DOUBLE_STRIKE));

    partials_w1b_kit::drive(
        &mut engine,
        |e| e.state().turn.phase == Phase::SecondMain,
        |_, pending| match pending {
            Pending::ChooseBlockers { .. } => {
                Some(PlayerAction::DeclareBlockers { blockers: vec![] })
            }
            _ => None,
        },
    );
    assert_eq!(life_of(&engine, p1), 12, "2*2 + 2*2 = 8 unblocked damage");

    partials_w1b_kit::walk_to_next_own_main(&mut engine, p0);
    assert!(!keywords(&engine, bears).contains(KeywordSet::FLYING));
    assert!(!keywords(&engine, bears).contains(KeywordSet::DOUBLE_STRIKE));
}
