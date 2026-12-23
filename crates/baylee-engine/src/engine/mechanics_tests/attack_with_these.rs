//! `Trigger::AttackWithThese` and `Amount::GreatestPowerFound` against made-up
//! cards: "whenever you attack with two or more creatures that …, you gain
//! life equal to the greatest power among them".

use super::*;
use baylee_cards_dsl::{Amount, Filter, PlayerRel, Trigger, triggered};
use baylee_core::ids::Defender;

const HORN: u32 = 99_822;
/// Two that match, by their vigilance, one that does not, and one that is
/// weaker than nothing.
const STRONG: u32 = 99_823;
const WEAK: u32 = 99_824;
const OTHER: u32 = 99_825;
const SHADE: u32 = 99_826;

static WATCHFUL: Filter = Filter::HasKeyword(KeywordSet::VIGILANCE);
static HORNS: &[AbilityDef] = &[triggered!(
    Trigger::AttackWithThese {
        n: 2,
        filter: &WATCHFUL
    },
    &[Effect::GainLifeFor {
        who: PlayerRel::You,
        amount: Amount::GreatestPowerFound
    }]
)];

fn cards() -> Vec<&'static CardDef> {
    let awake = KeywordSet::VIGILANCE;
    let none = KeywordSet::EMPTY;
    vec![
        card(HORN, face("Horn", "{0}", TypeSet::ARTIFACT), none, HORNS),
        card(STRONG, creature_face("Strong", "{0}", 3, 3), awake, &[]),
        card(WEAK, creature_face("Weak", "{0}", 1, 1), awake, &[]),
        card(OTHER, creature_face("Other", "{0}", 7, 7), none, &[]),
        card(SHADE, creature_face("Shade", "{0}", -2, 2), awake, &[]),
    ]
}

/// The life of the first seat after `attackers` attacked and the trigger is
/// done; `gone` leaves the battlefield while it is on the stack.
fn life_after(attackers: &[u32], gone: Option<u32>) -> i32 {
    let mut board = vec![HORN];
    board.extend(attackers);
    let mut engine = bench(0xA77, cards(), [Seat::with(&board), Seat::default()]);
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    let all: Vec<ObjectId> = attackers
        .iter()
        .flat_map(|card| objects(&engine, ZoneLocation::Battlefield, *card))
        .collect();
    let declared = all.iter().map(|id| (*id, Defender::Player(them())));
    let attackers = declared.collect();
    engine
        .apply(me(), PlayerAction::DeclareAttackers { attackers })
        .unwrap();
    if let Some(gone) = gone {
        assert!(!engine.state().zones.stack_is_empty());
        let gone = the(&engine, ZoneLocation::Battlefield, gone);
        move_to_graveyard(&mut engine, me(), gone);
    }
    walk_until(&mut engine, |e| e.state().zones.stack_is_empty());
    life(&engine, me())
}

#[test]
fn it_triggers_once_for_the_strongest_that_matches() {
    assert_eq!(life_after(&[STRONG, WEAK, OTHER], None), 23);
}

/// Fewer than two that match are not the attack it waits for.
#[test]
fn another_attacker_does_not_count_towards_the_number() {
    assert_eq!(life_after(&[STRONG, OTHER], None), 20);
}

/// CR 608.2h: what has left counts as it last was.
#[test]
fn the_strongest_counts_when_it_is_gone() {
    assert_eq!(life_after(&[STRONG, WEAK], Some(STRONG)), 23);
}

/// CR 107.1b: a negative power is no number of life.
#[test]
fn a_negative_power_is_nothing() {
    assert_eq!(life_after(&[SHADE, SHADE], None), 20);
}
