//! `cards/creatures/mv_2/tetsuko_umezawa_fugitive.rs`, played (report 01a23c74).
//!
//! Tetsuko Umezawa, Fugitive: "Creatures you control with power or toughness 1
//! or less can't be blocked."

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_core::preset::{HouseRules, RULES_REVISION};
use baylee_engine::choice::BlockOption;
use baylee_engine::turn::Phase;

fn tetsuko_umezawa_fugitive() -> CardIndex {
    card_index("ceeeacbc-01b0-4421-aaca-2ce6cdbe45d7")
}

fn lazotep_plating() -> CardIndex {
    card_index("ba0082fb-2d4c-489e-8140-93a6fa693fd0")
}

/// The rules a game plays by: Tetsuko's restriction changed with revision 1,
/// and a game below it plays as every record from before.
fn rules(revision: u16) -> HouseRules {
    HouseRules {
        rules_revision: revision,
        ..HouseRules::default()
    }
}

/// `attackers` attack p1, and the pairings p1 is offered come back: none
/// when the engine moves past the declaration without asking.
fn blocks_against(engine: &mut Engine<RegistryLookup>, attackers: &[ObjectId]) -> Vec<BlockOption> {
    let p1 = PlayerId::new(1);
    pass_until(engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    engine
        .apply(
            PlayerId::new(0),
            PlayerAction::DeclareAttackers {
                attackers: attackers
                    .iter()
                    .map(|a| (*a, Defender::Player(p1)))
                    .collect(),
            },
        )
        .expect("the attackers attack");
    pass_until(engine, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
            || e.state().turn.phase == Phase::SecondMain
    });
    match engine.pending().clone() {
        Pending::ChooseBlockers { blockers, .. } => blockers,
        _ => Vec::new(),
    }
}

/// Whether `blocks` lets `blocker` block `attacker`.
fn may_block(blocks: &[BlockOption], blocker: ObjectId, attacker: ObjectId) -> bool {
    blocks
        .iter()
        .any(|b| b.blocker == blocker && b.attackers.contains(&attacker))
}

/// A Zombie Army amassed three times under Tetsuko, at its controller's next
/// main phase, and the Gray Ogre that may or may not block it. The Army is a
/// 0/0 token with three +1/+1 counters: a 1/1, then a 2/2, then a 3/3.
fn grown_army(revision: u16) -> (Engine<RegistryLookup>, ObjectId, ObjectId) {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .battlefield(
            0,
            &[
                tetsuko_umezawa_fugitive(),
                island(),
                island(),
                island(),
                island(),
                island(),
                island(),
            ],
        )
        .battlefield(1, &[gray_ogre()])
        .hand(
            0,
            &[lazotep_plating(), lazotep_plating(), lazotep_plating()],
        )
        .house_rules(rules(revision))
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    tap_all_mana(&mut engine, p0);
    for _ in 0..3 {
        cast_with_floating(&mut engine, p0, lazotep_plating());
        pass_until(&mut engine, stack_is_empty);
    }
    let armies = tokens_of(&engine, p0);
    assert_eq!(armies.len(), 1, "one Army, amassed three times");
    let army = armies[0];
    assert_eq!(counters_on(&engine, army, CounterKind::P1P1), 3);
    assert_eq!(pt(&engine, army), (3, 3));

    // The token was made this turn: it attacks on p0's next turn.
    reach_their_main_phase(&mut engine, p1);
    reach_their_main_phase(&mut engine, p0);
    let ogre = on_battlefield(&engine, p1, gray_ogre()).expect("the Ogre");
    (engine, army, ogre)
}

/// A 3/3 Army has neither power nor toughness 1 or less: a creature may
/// block it. "Can't be blocked" is a restriction read as blockers are
/// declared (CR 509.1b), against the Army as it stands then, counters and
/// all. Read as a keyword granted in layer 6, it saw the token's power
/// before its counters, 0, and left the Army unblockable.
#[test]
fn a_grown_army_may_be_blocked_under_tetsuko() {
    let (mut engine, army, ogre) = grown_army(RULES_REVISION);
    assert!(!keywords(&engine, army).contains(KeywordSet::UNBLOCKABLE));
    let blocks = blocks_against(&mut engine, &[army]);
    assert!(
        may_block(&blocks, ogre, army),
        "the Ogre may block the 3/3 Army: {blocks:?}"
    );
}

/// Power 1 or less, or toughness 1 or less: a 1/1 and a 2/1 can't be
/// blocked. A 2/2 beside them is neither and may be.
#[test]
fn small_creatures_you_control_cant_be_blocked() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .battlefield(
            0,
            &[
                tetsuko_umezawa_fugitive(),
                raging_goblin(),
                savannah_lions(),
                grizzly_bears(),
            ],
        )
        .battlefield(1, &[gray_ogre()])
        .house_rules(rules(RULES_REVISION))
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);
    let goblin = on_battlefield(&engine, p0, raging_goblin()).expect("the Goblin");
    let lions = on_battlefield(&engine, p0, savannah_lions()).expect("the Lions");
    let bears = on_battlefield(&engine, p0, grizzly_bears()).expect("the Bears");
    let ogre = on_battlefield(&engine, p1, gray_ogre()).expect("the Ogre");

    let blocks = blocks_against(&mut engine, &[goblin, lions, bears]);
    assert!(
        !may_block(&blocks, ogre, goblin),
        "a 1/1 can't be blocked: {blocks:?}"
    );
    assert!(
        !may_block(&blocks, ogre, lions),
        "a 2/1 has toughness 1 and can't be blocked: {blocks:?}"
    );
    assert!(
        may_block(&blocks, ogre, bears),
        "a 2/2 is neither and may be blocked: {blocks:?}"
    );
}

/// Below rules revision 1 (every record from before the fix, the game of
/// report 01a23c74 among them) Tetsuko plays as she was played: the 3/3
/// Army can't be blocked.
#[test]
fn a_record_from_before_the_fix_plays_the_old_tetsuko() {
    let (mut engine, army, ogre) = grown_army(0);
    assert!(
        keywords(&engine, army).contains(KeywordSet::UNBLOCKABLE),
        "the old card grants the keyword"
    );
    let blocks = blocks_against(&mut engine, &[army]);
    assert!(
        !may_block(&blocks, ogre, army),
        "revision 0 leaves the Army unblockable: {blocks:?}"
    );
}
