//! Behavioral test for `cards/enchantments/auras/mv_2/temporal_isolation.rs`.

#[allow(clippy::wildcard_imports)]
use super::*;

fn temporal_isolation() -> CardIndex {
    card_index("cb5ab978-d9b1-4f2f-bf3a-5e28e96b9e2e")
}

#[test]
fn temporal_isolation_flashes_grants_shadow_and_prevents_all_damage_from_enchanted_creature() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[plains(), plains(), grizzly_bears()])
        .hand(0, &[temporal_isolation()])
        .battlefield(1, &[prodigal_sorcerer(), dauthi_marauder()])
        .start();
    keep_mulligans(&mut engine);
    next_turn_main(&mut engine, p1);

    let sorcerer = on_battlefield(&engine, p1, prodigal_sorcerer()).unwrap();
    let marauder = on_battlefield(&engine, p1, dauthi_marauder()).unwrap();

    // Flash Temporal Isolation on opponent's turn targeting Prodigal Sorcerer.
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == p0),
    );
    cast_aura_on(&mut engine, p0, temporal_isolation(), sorcerer);
    assert!(keywords(&engine, sorcerer).contains(KeywordSet::SHADOW));

    // Enchanted Prodigal Sorcerer's noncombat {T} ping deals 0 damage (prevented).
    let ping = granted_ability_on(&engine, sorcerer).unwrap();
    engine
        .apply(
            p1,
            PlayerAction::ActivateAbility {
                source: sorcerer,
                ability_index: ping,
            },
        )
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
    assert_eq!(
        life_of(&engine, p0),
        20,
        "noncombat damage from Sorcerer prevented"
    );

    // Attack with Dauthi Marauder (3/1 Shadow) while non-shadow Bears cannot block; then on Turn 3
    // verify Sorcerer also deals 0 combat damage if unblocked!
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p1),
    );
    engine
        .apply(
            p1,
            PlayerAction::DeclareAttackers {
                attackers: vec![(marauder, Defender::Player(p0))],
            },
        )
        .unwrap();
    next_turn_main(&mut engine, p0);
    assert_eq!(life_of(&engine, p0), 17);

    // P1 untaps and attacks with enchanted Sorcerer on Turn 4: Sorcerer deals 0 combat damage!
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p1),
    );
    engine
        .apply(
            p1,
            PlayerAction::DeclareAttackers {
                attackers: vec![(sorcerer, Defender::Player(p0))],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::PostCombatMain
    });
    assert_eq!(
        life_of(&engine, p0),
        17,
        "combat damage from Sorcerer also prevented"
    );
}
