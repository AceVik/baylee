//! "Take an extra turn after this one. During that turn, …"
//! (`Effect::ExtraTurnWith`, CR 500.7).
use super::*;
use baylee_cards_dsl::prelude::spell;
use baylee_cards_dsl::{Duration, Filter, Modifier};

const SURGE: u32 = 8180;
const AGAIN: u32 = 8181;
const BODY: u32 = 8182;

static SURGES: &[AbilityDef] = &[spell!(&[Effect::ExtraTurnWith {
    during: &[Effect::continuous(
        &Filter::CREATURE,
        Modifier::ModifyPT(2, 0),
        Duration::UntilEndOfTurn,
    )],
}])];
static AGAINS: &[AbilityDef] = &[spell!(&[Effect::TakeExtraTurn])];

fn table() -> Bench {
    let sorcery = |index, abilities| {
        card(
            index,
            face("Turner", "{0}", TypeSet::SORCERY),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    let mut engine = bench_now(
        8180,
        vec![
            sorcery(SURGE, SURGES),
            sorcery(AGAIN, AGAINS),
            card(
                BODY,
                creature_face("Body", "{1}", 1, 1),
                KeywordSet::EMPTY,
                &[],
            ),
        ],
        [
            Seat::with(&[BODY]).holding(&[SURGE, AGAIN]),
            Seat::with(&[]),
        ],
    );
    to_main(&mut engine, me());
    engine
}

fn cast(engine: &mut Bench, index: u32) {
    let spell = the(engine, ZoneLocation::Hand(me()), index);
    engine
        .apply(me(), PlayerAction::CastSpell { card: spell })
        .expect("free");
    settle(engine, me());
}

/// Who has each of the next turns, and the power of the creature in it.
fn turns(engine: &mut Bench, n: usize) -> Vec<(PlayerId, i16)> {
    (0..n)
        .map(|_| {
            let number = engine.state().turn.number;
            walk_until(engine, |e| {
                e.state().turn.number != number && matches!(e.pending(), Pending::Priority { .. })
            });
            let body = the(engine, ZoneLocation::Battlefield, BODY);
            let power = engine
                .state()
                .object(body)
                .and_then(|object| object.characteristics().power);
            (engine.state().turn.active, power.expect("a creature"))
        })
        .collect()
}

#[test]
fn what_is_said_of_the_extra_turn_begins_and_ends_with_it() {
    let mut engine = table();
    cast(&mut engine, SURGE);
    let body = the(&engine, ZoneLocation::Battlefield, BODY);
    let now = engine.state().object(body).expect("a creature");
    assert_eq!(now.characteristics().power, Some(1), "not this turn");
    assert_eq!(
        turns(&mut engine, 3),
        [(me(), 3), (them(), 1), (me(), 1)],
        "that turn and no other"
    );
}

/// The turn created last is taken first (CR 500.7), so it is another one.
#[test]
fn an_extra_turn_in_between_is_not_that_turn() {
    let mut engine = table();
    cast(&mut engine, SURGE);
    cast(&mut engine, AGAIN);
    assert_eq!(turns(&mut engine, 3), [(me(), 1), (me(), 3), (them(), 1)]);
}
