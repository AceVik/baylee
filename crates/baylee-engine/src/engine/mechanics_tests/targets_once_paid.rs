//! A second target that is there only if the additional cost was paid: "if
//! this spell was kicked, it deals 2 damage to another target creature" (CR
//! 702.33g), played by cards nobody printed.
//!
//! - Without the kicker the spell has one target and asks for one.
//! - With it, it asks for another; "another" can't be the first.
//! - Where there is no other, the kicker is not offered: the cast it leads to
//!   could not be finished (CR 601.2c).
//! - The optional cost of a card with no kicker is asked and read the same
//!   way, behind its own words.

use super::*;
use baylee_cards_dsl::{Amount, Condition, Filter, TargetConstraint, TargetSpec, spell};

const JOLT: u32 = 7589;
const CLAP: u32 = 7590;
const BEAR: u32 = 7591;
const TWIN: u32 = 7592;

static FREE_KICKER: &[Cost] = &[Cost::FREE];
const ANOTHER: TargetReq = TargetReq::times_kicked_plus(TargetSpec::Object(&Filter::CREATURE), 0)
    .with_constraint(TargetConstraint::DistinctFromPriorTargetGroups);
const HIT: Effect = Effect::DealDamage {
    target: TargetSpec::Object(&Filter::CREATURE),
    amount: Amount::Fixed(2),
};
static JOLT_ABILITIES: &[AbilityDef] = &[spell!(
    &[
        Effect::TapTarget,
        Effect::IfKicked {
            then: &[Effect::WithSecondTarget(&[HIT])],
            otherwise: &[],
        },
    ],
    targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
    second_targets = Some(ANOTHER)
)];
static CLAP_ABILITIES: &[AbilityDef] = &[spell!(
    &[
        Effect::TapTarget,
        Effect::IfCondition {
            condition: Condition::OptionalCostPaid,
            then: &[Effect::WithSecondTarget(&[HIT])],
            otherwise: &[],
        },
    ],
    targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
    second_targets = Some(ANOTHER)
)];

fn table(spell: u32, board: &[u32]) -> Bench {
    let instant = |index, name, additional_costs, optional_cost, abilities| {
        card(
            index,
            baylee_cards_dsl::FaceDef {
                additional_costs,
                rare: rare(baylee_cards_dsl::FaceRare {
                    optional_cost,
                    ..baylee_cards_dsl::FaceRare::NONE
                }),
                ..face(name, "{0}", TypeSet::INSTANT)
            },
            KeywordSet::EMPTY,
            abilities,
        )
    };
    let body = |index, name| {
        card(
            index,
            creature_face(name, "{0}", 5, 5),
            KeywordSet::EMPTY,
            &[],
        )
    };
    let mut engine = bench_now(
        7_589,
        vec![
            instant(JOLT, "Jolt", FREE_KICKER, None, JOLT_ABILITIES),
            instant(CLAP, "Clap", &[], Some(Cost::FREE), CLAP_ABILITIES),
            body(BEAR, "Bear"),
            body(TWIN, "Twin"),
        ],
        [
            Seat::with(board).holding(&[spell]).at(20),
            Seat::with(&[]).at(20),
        ],
    );
    to_main(&mut engine, me());
    engine
}

/// Casts it, paying the extra cost or not, and says whether it was offered.
fn cast(engine: &mut Bench, spell: u32, pay: bool) -> bool {
    let card = the(engine, ZoneLocation::Hand(me()), spell);
    engine
        .apply(me(), PlayerAction::CastSpell { card })
        .expect("castable");
    let answer = match engine.pending() {
        Pending::YesNo { .. } => PlayerAction::YesNo(pay),
        Pending::ChooseCastMode { .. } => PlayerAction::ChooseMode(usize::from(pay)),
        _ => return false,
    };
    engine.apply(me(), answer).expect("either");
    true
}

/// The creatures the cast asks for next, when it still asks.
fn asked(engine: &Bench) -> Option<Vec<ObjectId>> {
    match engine.pending() {
        Pending::ChooseTargets { options, min, .. } => {
            assert_eq!(*min, 1);
            Some(options.clone())
        }
        _ => None,
    }
}

fn aim(engine: &mut Bench, at: ObjectId) {
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![at],
                players: vec![],
            },
        )
        .expect("a legal target");
}

/// Whether each of these is tapped, and the damage on it.
fn state_of(engine: &Bench, id: ObjectId) -> (bool, u32) {
    let object = engine.state().object(id).expect("there");
    (
        object.status.contains(crate::object::Status::TAPPED),
        object.damage.into(),
    )
}

fn on_board(engine: &Bench, index: u32) -> ObjectId {
    the(engine, ZoneLocation::Battlefield, index)
}

#[test]
fn unpaid_it_has_one_target() {
    for spell in [JOLT, CLAP] {
        let mut engine = table(spell, &[BEAR, TWIN]);
        let (bear, twin) = (on_board(&engine, BEAR), on_board(&engine, TWIN));
        assert!(cast(&mut engine, spell, false), "offered");
        aim(&mut engine, bear);
        assert_eq!(asked(&engine), None);
        settle(&mut engine, me());
        assert_eq!(state_of(&engine, bear), (true, 0));
        assert_eq!(state_of(&engine, twin), (false, 0));
    }
}

#[test]
fn paid_it_has_another() {
    for spell in [JOLT, CLAP] {
        let mut engine = table(spell, &[BEAR, TWIN]);
        let (bear, twin) = (on_board(&engine, BEAR), on_board(&engine, TWIN));
        assert!(cast(&mut engine, spell, true), "offered");
        aim(&mut engine, bear);
        assert_eq!(asked(&engine), Some(vec![twin]));
        aim(&mut engine, twin);
        settle(&mut engine, me());
        assert_eq!(state_of(&engine, bear), (true, 0));
        assert_eq!(state_of(&engine, twin), (false, 2));
    }
}

#[test]
fn it_is_not_offered_with_no_other_target() {
    for spell in [JOLT, CLAP] {
        let mut engine = table(spell, &[BEAR]);
        let bear = on_board(&engine, BEAR);
        assert!(!cast(&mut engine, spell, true));
        aim(&mut engine, bear);
        settle(&mut engine, me());
        assert_eq!(state_of(&engine, bear), (true, 0));
    }
}
