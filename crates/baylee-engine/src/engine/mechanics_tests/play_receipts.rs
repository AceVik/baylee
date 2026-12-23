//! `Effect::CaptureAffected` around a lone `Effect::Play` ("if you cast a
//! spell this way"), and `Effect::InsteadOfGraveyard` ("if that spell would
//! be put into a graveyard, … instead").

use super::*;
use crate::zone::Zone;
use baylee_cards_dsl::{
    Amount, Condition, Filter, PlayCostMode, PlayCount, PlaySource, PlayerRel, SpellDetour,
    TargetSpec, ZoneRef,
};

const DRIVER: u32 = 99_785;
const BOLT: u32 = 99_786;
const RITE: u32 = 99_787;
const DUES: u32 = 99_788;
const BEAST: u32 = 99_789;
const NO: u32 = 99_790;

const OFFER: Effect = Effect::Play {
    source: PlaySource::Zone {
        zone: ZoneRef::Hand,
        owner: PlayerRel::You,
    },
    filter: &Filter::NONLAND,
    controller: PlayerRel::You,
    count: PlayCount::One,
    cost: PlayCostMode::WithoutPayingManaCost,
    cast_only: true,
    copy: false,
    exile_instead_of_graveyard: false,
    optional: true,
};

/// "You may cast a spell from your hand. If an instant spell cast this way
/// would be put into a graveyard, it goes `to` instead."
macro_rules! detour {
    ($to:expr) => {
        free(
            &[Effect::CaptureAffected {
                first: &[OFFER],
                then: &[Effect::ForEachRemembered {
                    filter: &Filter::INSTANT,
                    effects: &[Effect::InsteadOfGraveyard {
                        spell: TargetSpec::EventObject,
                        to: $to,
                    }],
                }],
            }],
            None,
        )
    };
}

const TO_EXILE: u32 = 0;
const BELOW: u32 = 1;
const COUNTED: u32 = 2;
static DRIVE: &[AbilityDef] = &[
    detour!(SpellDetour::Exile),
    detour!(SpellDetour::LibraryBottom),
    // One life for every card played this way, and ten if there is none.
    free(
        &[Effect::CaptureAffected {
            first: &[OFFER],
            then: &[
                Effect::GainLife {
                    amount: Amount::RememberedCount,
                },
                Effect::IfCondition {
                    condition: Condition::AmountAtLeast(Amount::RememberedCount, 1),
                    then: &[],
                    otherwise: &[Effect::GainLife {
                        amount: Amount::Fixed(10),
                    }],
                },
            ],
        }],
        None,
    ),
];

const fn does_nothing() -> AbilityDef {
    AbilityDef::Spell {
        effects: &[],
        targets: None,
        second_targets: None,
        third_targets: None,
        condition: None,
    }
}

static PLAIN: &[AbilityDef] = &[does_nothing()];
static COUNTERS: &[AbilityDef] = &[free(
    &[Effect::CounterTargetSpell],
    Some(TargetReq::exactly(TargetSpec::Spell(&Filter::Any), 1)),
)];

fn table(seed: u64, hand: &[u32]) -> Bench {
    let plain = |index, face, abilities| card(index, face, KeywordSet::EMPTY, abilities);
    let dues = FaceDef {
        mandatory_additional_costs: &[CostPart::Sacrifice(&Filter::YOUR_CREATURE)],
        ..face("Dues", "{4}", TypeSet::SORCERY)
    };
    let cards = vec![
        plain(DRIVER, face("Driver", "{0}", TypeSet::ARTIFACT), DRIVE),
        plain(BOLT, face("Bolt", "{4}", TypeSet::INSTANT), PLAIN),
        plain(RITE, face("Rite", "{4}", TypeSet::SORCERY), PLAIN),
        plain(DUES, dues, PLAIN),
        plain(BEAST, creature_face("Beast", "{0}", 1, 1), &[]),
        plain(NO, face("No", "{0}", TypeSet::ARTIFACT), COUNTERS),
    ];
    let mut engine = bench_now(
        seed,
        cards,
        [
            Seat::with(&[DRIVER, BEAST]).holding(hand),
            Seat::with(&[NO]),
        ],
    );
    to_main(&mut engine, me());
    engine
}

/// Uses the driver and answers its offer with `card`, or with nothing.
fn offered(engine: &mut Bench, ability: u32, card: Option<u32>) -> Option<ObjectId> {
    let driver = the(engine, ZoneLocation::Battlefield, DRIVER);
    let card = card.map(|index| the(engine, ZoneLocation::Hand(me()), index));
    activate(engine, me(), driver, ability);
    walk_until(engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    engine
        .apply(
            me(),
            PlayerAction::ChooseObjects {
                objects: card.into_iter().collect(),
            },
        )
        .expect("the offer takes this answer");
    card
}

fn zone(engine: &Bench, card: ObjectId) -> Zone {
    engine.state().object(card).expect("the card").zone
}

/// Only an instant goes into exile; the sorcery cast the same way does not.
#[test]
fn a_spell_cast_this_way_is_exiled_if_it_is_one_of_those_meant() {
    let mut engine = table(785, &[BOLT, RITE]);
    let bolt = offered(&mut engine, TO_EXILE, Some(BOLT)).unwrap();
    assert_eq!(zone(&engine, bolt), Zone::Stack);
    settle(&mut engine, me());
    assert_eq!(zone(&engine, bolt), Zone::Exile);
    let rite = offered(&mut engine, TO_EXILE, Some(RITE)).unwrap();
    settle(&mut engine, me());
    assert_eq!(zone(&engine, rite), Zone::Graveyard);
}

/// The bottom of the library, after it resolved and after it was countered.
#[test]
fn a_spell_cast_this_way_goes_under_the_library() {
    for countered in [false, true] {
        let mut engine = table(786, &[BOLT]);
        let bolt = offered(&mut engine, BELOW, Some(BOLT)).unwrap();
        if countered {
            engine
                .apply(me(), PlayerAction::PassPriority)
                .expect("the other seat answers the spell");
            let no = the(&engine, ZoneLocation::Battlefield, NO);
            activate(&mut engine, them(), no, 0);
            engine
                .apply(
                    them(),
                    PlayerAction::ChooseTargets {
                        objects: vec![bolt],
                        players: vec![],
                    },
                )
                .expect("the spell is a legal target");
        }
        settle(&mut engine, me());
        let library = engine.state().zones.list(ZoneLocation::Library(me()));
        assert_eq!(zone(&engine, bolt), Zone::Library, "countered: {countered}");
        // The first of the list is the bottom.
        assert_eq!(library.first(), Some(&bolt), "countered: {countered}");
    }
}

/// The creature sacrificed to pay for the spell was not cast this way, and
/// an offer nobody takes has cast nothing.
#[test]
fn only_what_was_cast_counts() {
    let mut engine = table(787, &[DUES, RITE]);
    let before = life(&engine, me());
    let dues = offered(&mut engine, COUNTED, Some(DUES)).unwrap();
    if matches!(engine.pending(), Pending::ChooseCards { .. }) {
        let beast = the(&engine, ZoneLocation::Battlefield, BEAST);
        engine
            .apply(
                me(),
                PlayerAction::ChooseObjects {
                    objects: vec![beast],
                },
            )
            .expect("the creature pays for the spell");
    }
    settle(&mut engine, me());
    assert!(objects(&engine, ZoneLocation::Battlefield, BEAST).is_empty());
    assert_eq!(zone(&engine, dues), Zone::Graveyard);
    assert_eq!(life(&engine, me()), before + 1);
    offered(&mut engine, COUNTED, None);
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), before + 11);
}
