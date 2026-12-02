//! Behavioral test for `cards/enchantments/auras/mv_3/leaden_fists.rs`.

#[allow(clippy::wildcard_imports)]
use super::*;

fn leaden_fists() -> CardIndex {
    card_index("d4bcbce9-9739-4828-9980-e21490b44346")
}

#[test]
fn leaden_fists_flashes_gives_plus_three_plus_three_and_keeps_creature_tapped() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .battlefield(0, &[island(), island(), island()])
        .hand(0, &[leaden_fists()])
        .battlefield(1, &[grizzly_bears()])
        .start();
    keep_mulligans(&mut engine);

    // On P1's Turn 2 combat, P1 attacks with Bears (tapped), then P0 flashes Leaden Fists onto it.
    let opp_bears = on_battlefield(&engine, p1, grizzly_bears()).unwrap();
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p1),
    );
    engine
        .apply(
            p1,
            PlayerAction::DeclareAttackers {
                attackers: vec![(opp_bears, Defender::Player(p0))],
            },
        )
        .unwrap();
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == p0),
    );
    cast_aura_on(&mut engine, p0, leaden_fists(), opp_bears);
    assert_eq!(
        pt(&engine, opp_bears),
        (5, 5),
        "enchanted creature gets +3/+3"
    );
    assert!(is_tapped(&engine, opp_bears));

    // P1 takes Turn 4 untap step: Leaden Fists prevents Grizzly Bears from untapping.
    next_turn_main(&mut engine, p1);
    assert!(
        is_tapped(&engine, opp_bears),
        "enchanted creature does not untap during its controller's untap step"
    );
}
