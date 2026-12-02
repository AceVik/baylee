//! `crates/cards/sets/2008/src/mor/cenn_s_tactician.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn cenn_s_tactician() -> CardIndex {
    card_index("9c4a3ca6-dcf9-4986-81da-bcfd46414bee")
}

fn mosquito_guard() -> CardIndex {
    card_index("6beaeec2-b4e9-4904-b817-c0118549d4a9")
}

#[test]
fn cenn_s_tactician_pumps_soldier_and_lets_it_block_an_extra_attacker() {
    let (mut e, p0, p1) = cr_start(
        Duel::new(SEED, plains())
            .battlefield(0, &[cenn_s_tactician(), mosquito_guard()])
            .battlefield(1, &[llanowar_elves(), llanowar_elves()]),
    );
    let guard = on_battlefield(&e, p0, mosquito_guard()).expect("Guard");
    let elves = all_on_battlefield(&e, p1, llanowar_elves());
    assert_eq!(elves.len(), 2);

    float_all_mana(&mut e, p0, 1);
    activate(&mut e, p0, cenn_s_tactician(), 0);
    choose_targets(&mut e, p0, vec![guard], vec![]);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(counters_on(&e, guard, CounterKind::P1P1), 1);
    assert_eq!(pt(&e, guard), (2, 2));

    reach_their_main_phase(&mut e, p1);
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseAttackers { .. })
    });
    e.apply(
        p1,
        PlayerAction::DeclareAttackers {
            attackers: vec![
                (elves[0], Defender::Player(p0)),
                (elves[1], Defender::Player(p0)),
            ],
        },
    )
    .unwrap();
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseBlockers { .. })
    });
    e.apply(
        p0,
        PlayerAction::DeclareBlockers {
            blockers: vec![(guard, elves[0]), (guard, elves[1])],
        },
    )
    .unwrap();
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseNumber { .. })
    });
    let Pending::ChooseNumber {
        player, min, max, ..
    } = e.pending().clone()
    else {
        unreachable!();
    };
    e.apply(player, PlayerAction::ChooseNumber(1_u32.clamp(min, max)))
        .unwrap();
    finish_combat(&mut e);

    assert_eq!(
        e.state().object(guard).expect("Guard survived").zone,
        Zone::Battlefield
    );
    assert_eq!(
        e.state().object(elves[0]).expect("Elf 0 died").zone,
        Zone::Graveyard
    );
    assert_eq!(
        e.state().object(elves[1]).expect("Elf 1 died").zone,
        Zone::Graveyard
    );
    assert_eq!(e.state().players[0].life, 20);
}
