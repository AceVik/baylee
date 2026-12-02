//! Behavioral test for `cards/enchantments/mv_3/hissing_miasma.rs`.

#[allow(clippy::wildcard_imports)]
use super::*;

fn hissing_miasma() -> CardIndex {
    card_index("e257d8e0-06e9-433d-a750-1962db399388")
}

#[test]
fn hissing_miasma_makes_attacker_controller_lose_one_life_per_creature_attacking_you() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[hissing_miasma(), llanowar_elves()])
        .battlefield(1, &[grizzly_bears(), gray_ogre()])
        .start();
    keep_mulligans(&mut engine);

    // P0's own attack against P1 does NOT trigger Hissing Miasma.
    let elves = on_battlefield(&engine, p0, llanowar_elves()).unwrap();
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p0),
    );
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(elves, Defender::Player(p1))],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::PostCombatMain
    });
    assert_eq!(
        life_of(&engine, p0),
        20,
        "your own attacker does not trigger Miasma"
    );

    // P1 attacks P0 with 2 creatures -> triggers twice -> P1 loses 2 life before damage.
    let bears = on_battlefield(&engine, p1, grizzly_bears()).unwrap();
    let ogre = on_battlefield(&engine, p1, gray_ogre()).unwrap();
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p1),
    );
    engine
        .apply(
            p1,
            PlayerAction::DeclareAttackers {
                attackers: vec![(bears, Defender::Player(p0)), (ogre, Defender::Player(p0))],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(
        life_of(&engine, p1),
        17,
        "19 from Elves combat, minus 2 from two Miasma triggers"
    );
}
