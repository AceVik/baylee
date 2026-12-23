//! "If an opponent has more life than you" (`LifeTotalOperand::HighestOpponent`)
//! and a creature as big as the highest life total says
//! (`PtCount::HighestLifeTotal`, `PtCount::HalfRoundedUp`).

use super::*;
use baylee_cards_dsl::{
    AmountCmp, Condition, Filter, KeywordSet, LifeTotalOperand, Modifier, PlayerRel, PtCount,
    static_ability,
};

const HALF: u32 = 99_840;
const REST: u32 = 99_841;
const AVATAR: u32 = 99_842;

static THEIRS: PtCount = PtCount::HighestLifeTotal(PlayerRel::EachOpponent);
static ALL: PtCount = PtCount::HighestLifeTotal(PlayerRel::EachPlayer);

static HALVES: &[AbilityDef] = &[static_ability!(
    Filter::This,
    Modifier::CharacteristicPT {
        count: PtCount::HalfRoundedUp(&THEIRS),
        toughness_plus: 0,
    }
)];
static RESTS: &[AbilityDef] = &[static_ability!(
    Filter::This,
    Modifier::CharacteristicPT {
        count: PtCount::Complement {
            from: 20,
            count: &ALL,
        },
        // So that it lives while everybody is at 20.
        toughness_plus: 1,
    }
)];
static AVATARS: &[AbilityDef] = &[static_ability!(
    Filter::This,
    Modifier::CharacteristicPT {
        count: PtCount::LifeTotal(PlayerRel::You),
        toughness_plus: 0,
    }
)];

fn table(mine: &'static [u32]) -> Bench {
    let cards = vec![
        card(
            HALF,
            creature_face("Half", "{3}{R}", 0, 0),
            KeywordSet::EMPTY,
            HALVES,
        ),
        card(
            REST,
            creature_face("Rest", "{1}{B}", 0, 0),
            KeywordSet::EMPTY,
            RESTS,
        ),
        card(
            AVATAR,
            creature_face("Avatar", "{4}{W}", 0, 0),
            KeywordSet::EMPTY,
            AVATARS,
        ),
    ];
    bench(
        840,
        cards,
        [Seat::with(mine), Seat::with(&[]), Seat::with(&[])],
    )
}

fn on_board(engine: &Bench, index: u32) -> ObjectId {
    the(engine, ZoneLocation::Battlefield, index)
}

fn lives(engine: &mut Bench, lives: [i32; 3]) {
    for (seat, life) in lives.into_iter().enumerate() {
        engine.state.players[seat].life = life;
    }
}

/// The highest of the opponents alone: not mine, not a teammate's, and not
/// that of a player who left.
#[test]
fn an_opponent_has_more_life_than_you() {
    let mut engine = table(&[HALF]);
    let source = on_board(&engine, HALF);
    let more = |engine: &Bench| {
        eval::condition_holds(
            engine.state(),
            me(),
            source,
            Condition::LifeTotalCompare {
                left: LifeTotalOperand::HighestOpponent,
                op: AmountCmp::GreaterThan,
                right: LifeTotalOperand::You,
            },
        )
    };
    lives(&mut engine, [10, 9, 12]);
    assert!(more(&engine), "one of two is enough");
    lives(&mut engine, [12, 9, 12]);
    assert!(!more(&engine), "as much is not more");
    lives(&mut engine, [10, 9, 12]);
    engine.state.players[0].team = Some(0);
    engine.state.players[2].team = Some(0);
    assert!(!more(&engine), "a teammate is no opponent");
    engine.state.players[0].team = None;
    engine.state.players[2].team = None;
    engine.state.players[2].loss = Some(crate::event::LossReason::Conceded);
    assert!(!more(&engine), "and somebody who left has none");
}

/// "Half the highest life total among your opponents, rounded up" and "20
/// minus the highest life total among players", as lives change.
#[test]
fn as_big_as_the_highest_life_total() {
    let mut engine = table(&[HALF, REST]);
    let (half, rest) = (on_board(&engine, HALF), on_board(&engine, REST));
    let sizes = |engine: &mut Bench, all: [i32; 3]| {
        lives(engine, all);
        let state = &engine.state;
        [half, rest].map(|id| {
            let object = state.object(id).expect("on the battlefield");
            let of = crate::layers::recompute(state, object).characteristics;
            (of.power, of.toughness)
        })
    };
    assert_eq!(
        sizes(&mut engine, [18, 7, 11]),
        [(Some(6), Some(6)), (Some(2), Some(3))]
    );
    assert_eq!(
        sizes(&mut engine, [5, 14, 11]),
        [(Some(7), Some(7)), (Some(6), Some(7))]
    );
    assert_eq!(
        sizes(&mut engine, [5, 1, 26]),
        [(Some(13), Some(13)), (Some(-6), Some(-5))],
        "a size may be less than nothing"
    );
}

/// A life total changes while no effect begins or ends, and the sizes that
/// read it change with it. A game below rules revision 6 keeps the size a
/// plain life total gave until something else moves.
#[test]
fn sizes_follow_a_life_total() {
    let power = |engine: &Bench, index| {
        let id = on_board(engine, index);
        let object = engine.state().object(id).expect("on the battlefield");
        object.characteristics().power
    };
    for (revision, avatar) in [(5, 40), (6, 33)] {
        let mut engine = table(&[AVATAR]);
        engine.state.rules_revision = revision;
        lives(&mut engine, [40, 40, 40]);
        engine.state.invalidate_projections();
        engine.state.refresh_characteristics();
        assert_eq!(power(&engine, AVATAR), Some(40));
        engine.state.change_life(me(), -7, Cause::Effect);
        engine.state.refresh_characteristics();
        assert_eq!(power(&engine, AVATAR), Some(avatar), "revision {revision}");
    }
    let mut engine = table(&[HALF, REST]);
    lives(&mut engine, [40, 40, 40]);
    engine.state.invalidate_projections();
    engine.state.refresh_characteristics();
    engine.state.change_life(them(), 9, Cause::Effect);
    engine.state.refresh_characteristics();
    assert_eq!(power(&engine, HALF), Some(25));
    assert_eq!(power(&engine, REST), Some(-29));
    assert!(engine.projection_is_fresh());
}
