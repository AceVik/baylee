//! `cards/2004/src/chk/ragged_veins.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn ragged_veins() -> CardIndex {
    card_index("c111703f-e37a-4eaf-b6e1-708a448e61aa")
}

/// `Ragged Veins` ({1}{B}, Flash Enchantment — Aura):
/// Can be flashed in after attackers/blockers or on opponent's turn; whenever
/// enchanted creature is dealt damage (even lethal damage), its controller
/// loses that much life.
#[test]
fn ragged_veins_flashes_and_causes_life_loss_even_on_lethal_damage() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[swamp(), swamp(), mountain()])
        .battlefield(1, &[grizzly_bears()])
        .hand(0, &[ragged_veins(), lightning_bolt()])
        .start();
    keep_mulligans(&mut engine);
    reach_their_main_phase(&mut engine, p1);

    let bears = on_battlefield(&engine, p1, grizzly_bears()).unwrap();
    let swamps = all_on_battlefield(&engine, p0, swamp());
    let mtn = on_battlefield(&engine, p0, mountain()).unwrap();

    // P1 declares Grizzly Bears attacking P0; P0 flashes Ragged Veins during Combat!
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p1),
    );
    engine
        .apply(
            p1,
            PlayerAction::DeclareAttackers {
                attackers: vec![(bears, Defender::Player(p0))],
            },
        )
        .unwrap();
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == p0),
    );
    tap_mana_where(&mut engine, p0, |id| swamps.contains(&id));
    cast_with_floating(&mut engine, p0, ragged_veins());
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![bears],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    // P0 bolts P1's 2/2 Bears (3 lethal damage -> Bears dies, P1 still loses 3 life!).
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == p0),
    );
    tap_mana_where(&mut engine, p0, |id| id == mtn);
    cast_with_floating(&mut engine, p0, lightning_bolt());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![bears],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p1, grizzly_bears()).is_some());
    assert_eq!(life_of(&engine, p1), 17);
    assert_eq!(life_of(&engine, p0), 20);
}
