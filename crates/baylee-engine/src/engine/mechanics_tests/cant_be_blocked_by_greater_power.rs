//! `Modifier::CantBeBlockedByGreaterPower` against made-up cards: "it can't
//! be blocked by creatures with greater power this combat".

use super::*;
use baylee_cards_dsl::{Amount, Duration, Filter, Modifier, Trigger, triggered};
use baylee_core::ids::Defender;

/// "Whenever a creature you control attacks, it can't be blocked by creatures
/// with greater power this combat."
const COACH: u32 = 99_794;
/// 2/2, and "{0}: Creatures you control get +1/+0 until end of turn."
const RUNNER: u32 = 99_795;
/// 4/4.
const GIANT: u32 = 99_796;
/// Three defenders, of power 2, 3 and 5.
const EVEN: u32 = 99_797;
const TALLER: u32 = 99_798;
const TALLEST: u32 = 99_799;

static COACHING: &[AbilityDef] = &[triggered!(
    Trigger::Attacks(&Filter::YOUR_CREATURE),
    &[Effect::ModifyEvent {
        modifier: Modifier::CantBeBlockedByGreaterPower,
        duration: Duration::UntilEndOfCombat,
    }]
)];
static GROWING: &[AbilityDef] = &[free(
    &[Effect::PumpFilter {
        filter: &Filter::YOUR_CREATURE,
        controlled_by: None,
        power: Amount::Fixed(1),
        toughness: Amount::Fixed(0),
        keywords: KeywordSet::EMPTY,
        duration: Duration::UntilEndOfTurn,
    }],
    None,
)];

fn cards() -> Vec<&'static CardDef> {
    let plain = |index, face, abilities| card(index, face, KeywordSet::EMPTY, abilities);
    vec![
        plain(COACH, face("Coach", "{0}", TypeSet::ENCHANTMENT), COACHING),
        plain(RUNNER, creature_face("Runner", "{0}", 2, 2), GROWING),
        plain(GIANT, creature_face("Giant", "{0}", 4, 4), &[]),
        plain(EVEN, creature_face("Even", "{0}", 2, 9), &[]),
        plain(TALLER, creature_face("Taller", "{0}", 3, 9), &[]),
        plain(TALLEST, creature_face("Tallest", "{0}", 5, 9), &[]),
    ]
}

fn on_board(engine: &Bench, index: u32) -> ObjectId {
    the(engine, ZoneLocation::Battlefield, index)
}

/// Seat 0 attacks with Runner and Giant.
fn attacked(seed: u64, mine: &[u32]) -> Bench {
    let theirs = Seat::with(&[EVEN, TALLER, TALLEST]);
    let mut engine = bench(seed, cards(), [Seat::with(mine), theirs]);
    walk_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == me()),
    );
    let attackers = [RUNNER, GIANT]
        .map(|index| (on_board(&engine, index), Defender::Player(them())))
        .to_vec();
    engine
        .apply(me(), PlayerAction::DeclareAttackers { attackers })
        .expect("they attack");
    engine
}

/// Which of the defenders may block the attacker, by card index.
fn blockers_of(engine: &mut Bench, attacker: u32) -> Vec<u32> {
    walk_until(engine, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    let attacker = on_board(engine, attacker);
    let Pending::ChooseBlockers {
        blockers: options, ..
    } = engine.pending()
    else {
        unreachable!()
    };
    [EVEN, TALLER, TALLEST]
        .into_iter()
        .filter(|index| {
            let blocker = on_board(engine, *index);
            options
                .iter()
                .any(|o| o.blocker == blocker && o.attackers.contains(&attacker))
        })
        .collect()
}

/// Each attacker is measured by its own power, not by that of the card the
/// restriction comes from or of another attacker; equal power may block.
#[test]
fn each_attacker_is_measured_by_its_own_power() {
    let mut engine = attacked(794, &[COACH, RUNNER, GIANT]);
    settle(&mut engine, me());
    assert_eq!(blockers_of(&mut engine, RUNNER), [EVEN]);
    assert_eq!(blockers_of(&mut engine, GIANT), [EVEN, TALLER]);
}

/// Without the restriction everybody blocks.
#[test]
fn without_the_coach_everybody_blocks() {
    let mut engine = attacked(795, &[RUNNER, GIANT]);
    assert_eq!(blockers_of(&mut engine, RUNNER), [EVEN, TALLER, TALLEST]);
}

/// The power is read as blockers are declared (CR 509.1b), not as the
/// trigger resolved.
#[test]
fn the_power_is_read_as_blockers_are_declared() {
    let mut engine = attacked(796, &[COACH, RUNNER, GIANT]);
    settle(&mut engine, me());
    let runner = on_board(&engine, RUNNER);
    activate(&mut engine, me(), runner, 0);
    settle(&mut engine, me());
    assert_eq!(blockers_of(&mut engine, RUNNER), [EVEN, TALLER]);
    assert_eq!(
        blockers_of(&mut engine, GIANT),
        [EVEN, TALLER, TALLEST],
        "five may block five"
    );
}
