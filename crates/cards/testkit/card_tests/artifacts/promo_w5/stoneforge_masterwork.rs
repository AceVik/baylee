//! `cards/artifacts/.../stoneforge_masterwork.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn stoneforge_masterwork() -> CardIndex {
    card_index("83db5c28-e172-4a4d-9324-ed5ade5255bc")
}

/// Equipped creature gets `+1/+1` for each other creature you control that
/// shares a creature type with it, ignoring mismatched types and opponent's board.
#[test]
fn stoneforge_masterwork_counts_other_your_creatures_sharing_type() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                stoneforge_masterwork(),
                llanowar_elves(),
                llanowar_elves(),
                llanowar_elves(),
                gray_ogre(),
                forest(),
                forest(),
            ],
        )
        .battlefield(1, &[llanowar_elves()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let elves = all_on_battlefield(&engine, p0, llanowar_elves());
    let host = elves[0];

    // Equip {2} onto one Llanowar Elves: 2 other Elves you control share Elf/Druid -> +2/+2 (3/3).
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, stoneforge_masterwork(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![host],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, host), (3, 3));
}
