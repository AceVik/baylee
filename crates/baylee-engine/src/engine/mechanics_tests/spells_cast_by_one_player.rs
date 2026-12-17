//! `Amount::HighestSpellsCastThisTurn` (Mindbreak Trap: "if an opponent cast
//! three or more spells this turn"): the most spells one player of `who`
//! cast this turn, not the group's total. Its ruling of 2025-09-19: three
//! opponents casting one spell each won't work. Played by a probe nobody
//! printed at a table of three — "{0}: You gain life equal to the greatest
//! number of spells one opponent cast this turn" — and asked of the
//! condition the Trap's alternative cost is read as.

use super::*;
use baylee_cards_dsl::{Amount, Condition, PlayerRel};

const COUNTER: u32 = 7710;

static HIGHEST: Amount = Amount::HighestSpellsCastThisTurn(PlayerRel::EachOpponent);

static COUNTER_ABILITIES: &[AbilityDef] = &[free(
    &[Effect::GainLife {
        amount: Amount::HighestSpellsCastThisTurn(PlayerRel::EachOpponent),
    }],
    None,
)];

fn table() -> Bench {
    let defs: Vec<&'static CardDef> = vec![card(
        COUNTER,
        face("Counter", "{0}", TypeSet::ARTIFACT),
        KeywordSet::EMPTY,
        COUNTER_ABILITIES,
    )];
    let mut engine = bench(
        7710,
        defs,
        [Seat::with(&[COUNTER]), Seat::default(), Seat::default()],
    );
    to_main(&mut engine, me());
    engine
}

/// Writes how many spells each seat cast this turn, the tally the cast
/// keeps (`PerTurn::spells_cast`).
fn casts(engine: &mut Bench, counts: [u32; 3]) {
    let state = engine.dev_state_mut(me()).expect("the harness may set up");
    state.per_turn.spells_cast = counts.to_vec();
}

fn third() -> PlayerId {
    PlayerId::new(2)
}

fn three_by_one(engine: &Bench) -> bool {
    crate::eval::condition_holds(
        engine.state(),
        me(),
        the(engine, ZoneLocation::Battlefield, COUNTER),
        Condition::AmountAtLeast(HIGHEST, 3),
    )
}

/// Two opponents with one and two spells: the highest is two, though the
/// opponents cast three between them; the probe's controller's own casts
/// never count.
#[test]
fn the_highest_count_is_one_opponents_not_the_opponents_together() {
    let mut engine = table();
    casts(&mut engine, [5, 1, 2]);
    assert!(
        !three_by_one(&engine),
        "1 + 2 opponents' casts are not three by one"
    );

    let counter = the(&engine, ZoneLocation::Battlefield, COUNTER);
    let before = life(&engine, me());
    activate(&mut engine, me(), counter, 0);
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), before + 2, "the greater of 1 and 2");
}

/// One opponent who cast three is enough.
#[test]
fn one_opponent_with_three_casts_meets_the_bound() {
    let mut engine = table();
    casts(&mut engine, [0, 0, 3]);
    assert!(three_by_one(&engine));
    assert_eq!(engine.state().per_turn.spells_cast_by(third()), 3);

    let counter = the(&engine, ZoneLocation::Battlefield, COUNTER);
    let before = life(&engine, me());
    activate(&mut engine, me(), counter, 0);
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), before + 3);
}
