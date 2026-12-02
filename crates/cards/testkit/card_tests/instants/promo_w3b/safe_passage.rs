//! `Safe Passage` — `{2}{W}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn safe_passage() -> CardIndex {
    card_index("dfa459a1-b065-4488-88d3-4da388261b52")
}

/// Oracle: "Prevent all damage that would be dealt to you and creatures you control
/// this turn."
#[test]
fn safe_passage_prevents_combat_and_spell_damage_to_you_and_your_creatures_only() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .hand(0, &[safe_passage(), index::SHOCK, index::SHOCK])
        .hand(1, &[index::SHOCK])
        .battlefield(
            0,
            &[
                plains(),
                plains(),
                plains(),
                mountain(),
                index::ELITE_VANGUARD,
            ],
        )
        .battlefield(1, &[index::HILL_GIANT, mountain()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // Move to P1's main phase. P1 passes priority -> P0 casts Safe Passage.
    reach_their_main_phase(&mut engine, p1);
    engine.apply(p1, PlayerAction::PassPriority).unwrap();

    let vanguard = on_battlefield(&engine, p0, index::ELITE_VANGUARD).unwrap();
    let giant = on_battlefield(&engine, p1, index::HILL_GIANT).unwrap();

    crate::card_tests::instants::float_one_mana(&mut engine, p0);
    crate::card_tests::instants::float_one_mana(&mut engine, p0);
    crate::card_tests::instants::float_one_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, safe_passage());
    pass_until(&mut engine, stack_is_empty);

    // P1 casts Shock at P0's face -> prevented (life stays 20).
    let p1_shock = in_hand(&engine, p1, index::SHOCK).unwrap();
    tap_all_mana(&mut engine, p1);
    engine
        .apply(p1, PlayerAction::CastSpell { card: p1_shock })
        .unwrap();
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p0],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(life_of(&engine, p0), 20, "spell damage to P0 prevented");

    // P1 attacks with 3/3 Hill Giant, P0 blocks with 2/1 Elite Vanguard:
    // Elite Vanguard takes 0 damage and survives, while Hill Giant still takes 2 damage!
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    engine
        .apply(
            p1,
            PlayerAction::DeclareAttackers {
                attackers: vec![(giant, Defender::Player(p0))],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::DeclareBlockers {
                blockers: vec![(vanguard, giant)],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| e.state().turn.phase == Phase::SecondMain);
    assert_eq!(
        partials_w1b_kit::zone_of(&engine, vanguard),
        Zone::Battlefield,
        "damage to your blocking creature was prevented"
    );
    assert_eq!(
        partials_w1b_kit::damage_on(&engine, giant),
        2,
        "opposing attacker still takes damage normally"
    );

    // Noncombat spell damage to Vanguard on same turn is also prevented, then expires next turn.
    engine.apply(p1, PlayerAction::PassPriority).unwrap();
    cast_from_hand(&mut engine, p0, index::SHOCK);
    aim_at(&mut engine, p0, vanguard);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(
        partials_w1b_kit::zone_of(&engine, vanguard),
        Zone::Battlefield
    );
    assert_eq!(partials_w1b_kit::damage_on(&engine, vanguard), 0);

    // Next turn (P0's turn): protection has expired, so Shock kills Elite Vanguard.
    partials_w1b_kit::walk_to_next_own_main(&mut engine, p0);
    cast_from_hand(&mut engine, p0, index::SHOCK);
    aim_at(&mut engine, p0, vanguard);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(
        partials_w1b_kit::zone_of(&engine, vanguard),
        Zone::Graveyard
    );
}
