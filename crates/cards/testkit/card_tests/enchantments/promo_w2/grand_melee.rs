//! `cards/2002/src/ons/grand_melee.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn grand_melee() -> CardIndex {
    card_index("1accf98a-0905-4a9d-9ab3-72e9f853f4ab")
}

/// `Grand Melee` ({3}{R}, Enchantment):
/// All creatures attack each combat if able and block each combat if able.
#[test]
fn grand_melee_forces_all_creatures_to_attack_and_block_each_combat() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[grand_melee(), grizzly_bears()])
        .battlefield(1, &[llanowar_elves()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    let elves = on_battlefield(&engine, p1, llanowar_elves()).unwrap();

    // Attack: passing 0 attackers is refused when Grizzly Bears is able to attack.
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p0),
    );
    assert!(
        engine
            .apply(p0, PlayerAction::DeclareAttackers { attackers: vec![] })
            .is_err()
    );
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(bears, Defender::Player(p1))],
            },
        )
        .unwrap();

    // Block: passing 0 blockers is refused when Llanowar Elves is able to block.
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseBlockers { player, .. } if *player == p1),
    );
    assert!(
        engine
            .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
            .is_err()
    );
    engine
        .apply(
            p1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(elves, bears)],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain && stack_is_empty(e)
    });

    assert!(in_graveyard(&engine, p1, llanowar_elves()).is_some());
    assert!(on_battlefield(&engine, p0, grizzly_bears()).is_some());
}
