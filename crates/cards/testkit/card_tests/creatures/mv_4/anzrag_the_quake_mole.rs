//! `creatures/mv_4/anzrag_the_quake_mole.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn anzrag() -> CardIndex {
    card_index("4adcd967-9ff7-4940-b8b9-0c4215bbcb75")
}

/// "Whenever Anzrag becomes blocked, untap each creature you control. After
/// this phase, there is an additional combat phase.": once, however many
/// creatures block.
#[test]
fn anzrag_blocked_untaps_your_creatures_and_adds_one_combat() {
    let mut e = lk::game_now(
        SEED,
        &[anzrag(), index::GRIZZLY_BEARS],
        &[index::LLANOWAR_ELVES, index::LLANOWAR_ELVES],
        &[],
        &[],
    );
    let mole = lk::obj(&e, P0, anzrag());
    let bears = lk::obj(&e, P0, index::GRIZZLY_BEARS);
    let elves = all_on_battlefield(&e, P1, index::LLANOWAR_ELVES);
    let turn = e.state().turn.number;

    lk::attack(&mut e, &[mole, bears]);
    assert!(lk::tapped(&e, mole) && lk::tapped(&e, bears));
    // Two blockers, one trigger.
    lk::block(&mut e, &[(elves[0], mole), (elves[1], mole)]);
    assert_eq!(
        e.state().zones.list(ZoneLocation::Stack).len(),
        1,
        "once, however many block"
    );
    lk::settle(&mut e);
    assert!(
        !lk::tapped(&e, mole) && !lk::tapped(&e, bears),
        "each creature P0 controls untapped"
    );

    // His eight damage is divided between the two Elves.
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseNumber { .. })
    });
    while matches!(e.pending(), Pending::ChooseNumber { .. }) {
        e.apply(P0, PlayerAction::ChooseNumber(4)).unwrap();
    }

    // The added combat: both attack again in the same turn. Nobody blocks,
    // so there is no third.
    let able = lk::attackers_offered(&mut e);
    assert_eq!(lk::life(&e, P1), 18, "the Bears' first attack");
    assert_eq!(e.state().turn.number, turn, "the same turn");
    assert!(able.contains(&mole) && able.contains(&bears));
    lk::declare(&mut e, &[mole, bears]);
    pass_until(&mut e, |e| {
        e.state().turn.phase == Phase::SecondMain
            || matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    assert_eq!(e.state().turn.phase, Phase::SecondMain, "no third combat");
    assert_eq!(lk::life(&e, P1), 8);
    assert!(lk::tapped(&e, mole), "and nothing untapped him");
}

/// "{3}{R}{R}{G}{G}: Anzrag must be blocked each combat this turn if able.":
/// no block is refused, one blocker is enough, and the added combat asks
/// the same.
#[test]
fn anzrag_must_be_blocked_in_every_combat_of_the_turn() {
    let mut e = lk::game_now(
        SEED,
        &[anzrag()],
        &[index::LLANOWAR_ELVES, index::LLANOWAR_ELVES],
        &[],
        &[],
    );
    let mole = lk::obj(&e, P0, anzrag());
    let elves = all_on_battlefield(&e, P1, index::LLANOWAR_ELVES);
    lk::float(
        &mut e,
        P0,
        &[
            (ManaColor::Colorless, 3),
            (ManaColor::Red, 2),
            (ManaColor::Green, 2),
        ],
    );
    lk::use_ability(&mut e, P0, anzrag(), 1, &[], &[]);

    let no_block = PlayerAction::DeclareBlockers { blockers: vec![] };
    for (round, &blocker) in elves.iter().enumerate() {
        lk::attack(&mut e, &[mole]);
        assert!(
            e.apply(P1, no_block.clone()).is_err(),
            "combat {round}: Anzrag must be blocked while a creature is able"
        );
        lk::block(&mut e, &[(blocker, mole)]);
        lk::settle(&mut e);
    }
    // Both Elves died to him; nobody is able, so no block is legal again.
    lk::attack(&mut e, &[mole]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, P1), 12);
}

/// Without the ability the defender may decline to block.
#[test]
fn anzrag_need_not_be_blocked_before_the_ability() {
    let mut e = lk::game_now(SEED, &[anzrag()], &[index::GRIZZLY_BEARS], &[], &[]);
    let mole = lk::obj(&e, P0, anzrag());
    lk::attack(&mut e, &[mole]);
    lk::block(&mut e, &[]);
}
