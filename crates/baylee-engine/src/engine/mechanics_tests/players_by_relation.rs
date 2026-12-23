//! Players named by their relation to another player than "you": everybody but
//! that one, that one's opponents, your opponents who attack them.

use super::*;
use baylee_cards_dsl::{Amount, Filter, PlayerRel, Trigger, Whose, triggered};

const WATCHER: u32 = 99_600;
const SPARK: u32 = 99_601;

/// Whoever casts: one life to each other player, ten to each of their
/// opponents.
static WATCHES: &[AbilityDef] = &[triggered!(
    Trigger::SpellCast(&Filter::Any),
    &[
        Effect::GainLifeFor {
            amount: Amount::Fixed(1),
            who: PlayerRel::OtherThan(Whose::EventPlayer),
        },
        Effect::GainLifeFor {
            amount: Amount::Fixed(10),
            who: PlayerRel::OpponentsOf(Whose::EventPlayer),
        },
    ]
)];

fn third() -> PlayerId {
    PlayerId::new(2)
}

fn lives(engine: &Bench) -> [i32; 3] {
    [me(), them(), third()].map(|seat| life(engine, seat))
}

/// Player 1 has cast a spell and the first player's trigger waits.
fn watched(seed: u64) -> Bench {
    let mut engine = bench_now(
        seed,
        vec![
            card(
                WATCHER,
                face("Watcher", "{1}", TypeSet::ARTIFACT),
                KeywordSet::EMPTY,
                WATCHES,
            ),
            card(
                SPARK,
                face("Spark", "{0}", TypeSet::ARTIFACT),
                KeywordSet::EMPTY,
                &[],
            ),
        ],
        [
            Seat::with(&[WATCHER]),
            Seat::default().holding(&[SPARK]),
            Seat::default(),
        ],
    );
    to_main(&mut engine, them());
    let spark = the(&engine, ZoneLocation::Hand(them()), SPARK);
    engine
        .apply(them(), PlayerAction::CastSpell { card: spark })
        .expect("a free artifact in a main phase");
    engine
}

#[test]
fn the_player_of_the_event_is_the_one_left_out() {
    let mut engine = watched(800);
    let before = lives(&engine);
    settle(&mut engine, them());
    assert_eq!(lives(&engine), [before[0] + 11, before[1], before[2] + 11]);
}

/// CR 800.4i: a player who has left still had these opponents.
#[test]
fn a_caster_who_has_left_still_has_opponents() {
    let mut engine = watched(801);
    let before = lives(&engine);
    engine
        .apply(them(), PlayerAction::Concede)
        .expect("a player may concede");
    walk_until(&mut engine, |e| {
        e.state().zones.list(ZoneLocation::Stack).is_empty()
    });
    assert_eq!(life(&engine, me()), before[0] + 11);
    assert_eq!(life(&engine, third()), before[2] + 11);
}
