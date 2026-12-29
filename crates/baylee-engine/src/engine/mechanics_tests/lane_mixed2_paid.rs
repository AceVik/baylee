//! "Exile target creature with mana value 3 or less. If the optional cost was
//! paid, instead exile target creature" (CR 601.2b, 601.2c).

use super::*;
use crate::choice::CastModeKind;
use baylee_cards_dsl::{Filter, TargetReq, TargetSpec, cost, spell};

const PACT: u32 = 9890;
const SMALL: u32 = 9891;
const LARGE: u32 = 9892;
const RELIC: u32 = 9893;

static TWO_OR_LESS: Filter = Filter::And(&[Filter::CREATURE, Filter::CmcAtMost(2)]);
static EITHER: Filter = Filter::ByOptionalCost {
    ordinary: &TWO_OR_LESS,
    paid: &Filter::CREATURE,
};
static EXILE: &[AbilityDef] = &[spell!(
    &[Effect::exile(TargetSpec::Object(&EITHER))],
    targets = Some(TargetReq::one(TargetSpec::Object(&EITHER)))
)];

fn table(mine: &[u32], theirs: &[u32]) -> Bench {
    let cards = vec![
        card(
            PACT,
            FaceDef {
                rare: rare(FaceRare {
                    optional_cost: Some(cost!(Sacrifice(&Filter::YOUR_ARTIFACT))),
                    ..FaceRare::NONE
                }),
                ..face("Pact", "{0}", TypeSet::SORCERY)
            },
            KeywordSet::EMPTY,
            EXILE,
        ),
        card(
            SMALL,
            creature_face("Small", "{2}", 2, 2),
            KeywordSet::EMPTY,
            &[],
        ),
        card(
            LARGE,
            creature_face("Large", "{5}", 5, 5),
            KeywordSet::EMPTY,
            &[],
        ),
        card(
            RELIC,
            face("Relic", "{1}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            &[],
        ),
    ];
    let mut engine = bench_now(
        9890,
        cards,
        [Seat::with(mine).holding(&[PACT]), Seat::with(theirs)],
    );
    to_main(&mut engine, me());
    engine
}

fn begin(engine: &mut Bench) -> Result<(), EngineError> {
    let pact = the(engine, ZoneLocation::Hand(me()), PACT);
    engine.apply(me(), PlayerAction::CastSpell { card: pact })
}

fn choose(engine: &mut Bench, pays: bool) {
    let Pending::ChooseCastMode { options, .. } = engine.pending() else {
        panic!("either way has a target, not {:?}", engine.pending());
    };
    let wanted = if pays {
        CastModeKind::OptionalCost
    } else {
        CastModeKind::Normal
    };
    let index = options
        .iter()
        .find(|option| option.kind == wanted)
        .expect("offered")
        .index;
    engine
        .apply(me(), PlayerAction::ChooseMode(index as usize))
        .unwrap();
}

/// The targets offered.
fn offered(engine: &Bench) -> Vec<ObjectId> {
    let Pending::ChooseTargets { options, .. } = engine.pending() else {
        panic!("a target is chosen, not {:?}", engine.pending());
    };
    options.clone()
}

/// Names the target, gives up the relic where the cost asks for one, resolves.
fn finish(engine: &mut Bench, target: ObjectId, pays: bool) {
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![target],
                players: vec![],
            },
        )
        .unwrap();
    if pays {
        let relic = the(engine, ZoneLocation::Battlefield, RELIC);
        engine
            .apply(
                me(),
                PlayerAction::ChooseObjects {
                    objects: vec![relic],
                },
            )
            .expect("the relic pays");
    }
    settle(engine, me());
}

#[test]
fn the_paid_cost_decides_which_creatures_may_be_exiled() {
    for pays in [false, true] {
        let mut engine = table(&[RELIC], &[SMALL, LARGE]);
        let small = the(&engine, ZoneLocation::Battlefield, SMALL);
        let large = the(&engine, ZoneLocation::Battlefield, LARGE);
        begin(&mut engine).expect("a target either way");
        choose(&mut engine, pays);
        let targets = offered(&engine);
        assert!(targets.contains(&small));
        assert_eq!(targets.contains(&large), pays);
        let target = if pays { large } else { small };
        finish(&mut engine, target, pays);
        assert_eq!(
            engine.state().object(target).map(|o| o.zone),
            Some(crate::zone::Zone::Exile),
            "still a legal target as it resolves (CR 608.2b)"
        );
        let relics = objects(&engine, ZoneLocation::Battlefield, RELIC);
        assert_eq!(relics.is_empty(), pays);
    }
}

#[test]
fn only_a_payable_cost_makes_the_larger_creature_a_target() {
    // Nothing to give up, and nothing small enough: no cast.
    let mut engine = table(&[], &[LARGE]);
    let pact = the(&engine, ZoneLocation::Hand(me()), PACT);
    let (_, legal) = offer(&engine);
    assert!(!legal.castable.contains(&pact));
    assert!(begin(&mut engine).is_err());

    // With the relic the cost is the only way, so nobody is asked for it.
    let mut engine = table(&[RELIC], &[LARGE]);
    let large = the(&engine, ZoneLocation::Battlefield, LARGE);
    begin(&mut engine).expect("paying makes it a target");
    assert_eq!(offered(&engine), vec![large]);
    finish(&mut engine, large, true);
    assert!(objects(&engine, ZoneLocation::Battlefield, LARGE).is_empty());
    assert!(objects(&engine, ZoneLocation::Battlefield, RELIC).is_empty());
}
