//! An ability asks about its source as it was, though the card is on the
//! battlefield again as a new object (CR 400.7, 608.2h).

use super::*;
use baylee_cards_dsl::{Amount, Condition, Filter, RepeatDomain, TargetSpec, Trigger, triggered};
use baylee_core::generated::subtypes::enchantment::AURA;
use baylee_core::preset::RULES_REVISION;

const BIRD: u32 = 99_830;
const HUNTER: u32 = 99_831;
const BEAR: u32 = 99_832;
const CURSE: u32 = 99_833;

/// "When this creature dies, destroy each creature that dealt damage to it
/// this turn."
static REVENGE: &[AbilityDef] = &[
    triggered!(
        Trigger::Dies(&Filter::This),
        &[Effect::RepeatEach {
            domain: RepeatDomain::EachMatchingPermanent(&Filter::And(&[
                Filter::CREATURE,
                Filter::DealtDamageToSourceThisTurn,
            ])),
            effects: &[Effect::destroy(TargetSpec::EventObject)],
        }]
    ),
    // "If this creature is enchanted, you gain 1 life."
    free(
        &[Effect::IfCondition {
            condition: Condition::SourceMatches(&Filter::And(&[Filter::This, Filter::Enchanted])),
            then: &[Effect::GainLife {
                amount: Amount::Fixed(1),
            }],
            otherwise: &[],
        }],
        None,
    ),
];
static SHOT: &[AbilityDef] = &[free(
    &[Effect::DealDamage {
        amount: Amount::Fixed(1),
        target: TargetSpec::Object(&Filter::CREATURE),
    }],
    Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
)];

const CREATURE: TargetSpec = TargetSpec::Object(&Filter::CREATURE);
/// "Enchant creature."
static CURSED: &[AbilityDef] = &[baylee_cards_dsl::spell!(
    &[Effect::AttachSelf { target: CREATURE }],
    targets = Some(TargetReq::one(CREATURE))
)];

fn board(revision: u16) -> Bench {
    let creature = |index, name, abilities| {
        card(
            index,
            creature_face(name, "{0}", 1, 1),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    let curse = card(
        CURSE,
        FaceDef {
            subtypes: &[AURA],
            ..face("Curse", "{0}", TypeSet::ENCHANTMENT)
        },
        KeywordSet::EMPTY,
        CURSED,
    );
    let mut engine = bench_at(
        revision,
        830,
        vec![
            creature(BIRD, "Bird", REVENGE),
            creature(HUNTER, "Hunter", SHOT),
            creature(BEAR, "Bear", &[]),
            curse,
        ],
        [
            Seat::with(&[BIRD, HUNTER, BEAR]).holding(&[CURSE]),
            Seat::with(&[]),
        ],
    );
    to_main(&mut engine, me());
    let bird = the(&engine, ZoneLocation::Battlefield, BIRD);
    let curse = the(&engine, ZoneLocation::Hand(me()), CURSE);
    engine
        .apply(me(), PlayerAction::CastSpell { card: curse })
        .expect("a spell for nothing");
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![bird],
                players: vec![],
            },
        )
        .expect("a target");
    settle(&mut engine, me());
    engine
}

/// The Hunter shoots the Bird and the shot resolves; what triggers waits.
fn shoot_the_bird(engine: &mut Bench) {
    let hunter = the(engine, ZoneLocation::Battlefield, HUNTER);
    let bird = the(engine, ZoneLocation::Battlefield, BIRD);
    activate(engine, me(), hunter, 0);
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![bird],
                players: vec![],
            },
        )
        .expect("a target");
    walk_until(engine, |e| {
        objects(e, ZoneLocation::Battlefield, BIRD).is_empty()
            && matches!(e.pending(), Pending::Priority { .. })
    });
}

fn hunters_left(revision: u16, comes_back: bool) -> (usize, usize) {
    let mut engine = board(revision);
    shoot_the_bird(&mut engine);
    if comes_back {
        let bird = the(&engine, ZoneLocation::Graveyard(me()), BIRD);
        engine
            .state
            .move_object(
                bird,
                ZoneLocation::Battlefield,
                crate::zone::ZonePosition::Top,
                crate::event::Cause::Effect,
            )
            .expect("it returns");
        engine.refresh_offer();
    }
    settle(&mut engine, me());
    let left = |index| objects(&engine, ZoneLocation::Battlefield, index).len();
    (left(HUNTER), left(BEAR))
}

#[test]
fn a_creature_that_came_back_is_not_the_one_that_was_shot() {
    assert_eq!(hunters_left(RULES_REVISION, false), (0, 1));
    assert_eq!(hunters_left(RULES_REVISION, true), (0, 1));
    // COMPAT(rules_revision 6): below it the new Bird was asked about.
    assert_eq!(hunters_left(5, false), (0, 1));
    assert_eq!(hunters_left(5, true), (1, 1));
}

/// Enchanted as it left: the ability of the dead creature still says yes.
#[test]
fn it_was_enchanted_as_it_left() {
    let gained = |revision| {
        let mut engine = board(revision);
        let bird = the(&engine, ZoneLocation::Battlefield, BIRD);
        activate(&mut engine, me(), bird, 1);
        engine
            .state
            .move_object(
                bird,
                ZoneLocation::Graveyard(me()),
                crate::zone::ZonePosition::Top,
                crate::event::Cause::Effect,
            )
            .expect("it dies");
        engine.refresh_offer();
        settle(&mut engine, me());
        life(&engine, me()) - 20
    };
    assert_eq!(gained(RULES_REVISION), 1);
    assert_eq!(gained(5), 0);
}
