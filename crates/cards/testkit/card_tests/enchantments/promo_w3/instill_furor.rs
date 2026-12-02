//! `cards/2005/src/rav/instill_furor.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn instill_furor() -> CardIndex {
    card_index("5726c4b1-0613-4724-b1fc-2e7f398bf1af")
}

/// `Instill Furor` ({1}{R}, Enchantment — Aura):
/// Enchanted creature must be sacrificed at its controller's end step unless it
/// attacked that turn.
#[test]
fn instill_furor_survives_turn_when_attacking_and_sacrifices_when_idle() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[mountain(), mountain(), grizzly_bears()])
        .hand(0, &[instill_furor()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    cast_from_hand(&mut engine, p0, instill_furor());
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![bears],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    // Attack with Bears on Turn 1 -> survives end step.
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p0),
    );
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(bears, Defender::Player(p1))],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    reach_their_main_phase(&mut engine, p1);
    assert_eq!(life_of(&engine, p1), 18);
    assert!(on_battlefield(&engine, p0, grizzly_bears()).is_some());

    // Skip attacking on P0's Turn 2 -> sacrificed at P0's end step.
    reach_their_main_phase(&mut engine, p0);
    reach_their_main_phase(&mut engine, p1);
    assert!(in_graveyard(&engine, p0, grizzly_bears()).is_some());
    assert!(in_graveyard(&engine, p0, instill_furor()).is_some());
}
