//! "… unless that land had a nonbasic land type", said of a land returned to
//! its owner's hand as a cost (`Condition::ReturnedForCost`, CR 608.2h).

use super::*;
use baylee_cards_dsl::prelude::{spell, static_ability};
use baylee_cards_dsl::{Amount, Condition, Filter, Modifier, cost};
use baylee_core::generated::subtypes::land;
use baylee_core::types::SubtypeSet;

const SAGE: u32 = 99_710;
const OASIS: u32 = 99_711;
const BARE: u32 = 99_712;
const SAND: u32 = 99_713;
const TIDE: u32 = 99_714;

const ASKS: &[Effect] = &[Effect::IfCondition {
    condition: Condition::ReturnedForCost(&Filter::HasNonbasicLandType),
    then: &[Effect::GainLife {
        amount: Amount::Fixed(1),
    }],
    otherwise: &[Effect::GainLife {
        amount: Amount::Fixed(10),
    }],
}];
static SAGES: &[AbilityDef] = &[paid(cost!(ReturnToHand(&Filter::YOUR_LAND)), ASKS, None)];
/// "Lands you control are Deserts in addition to their other types."
static SANDS: &[AbilityDef] = &[static_ability!(
    Filter::YOUR_LAND,
    Modifier::AddSubtype(land::DESERT)
)];
static TIDES: &[AbilityDef] = &[spell!(ASKS)];

fn table(mine: &[u32]) -> Bench {
    let mut engine = bench_now(
        99_710,
        vec![
            card(
                SAGE,
                face("Sage", "{0}", TypeSet::ENCHANTMENT),
                KeywordSet::EMPTY,
                SAGES,
            ),
            card(
                OASIS,
                FaceDef {
                    subtypes: &[land::DESERT],
                    ..face("Oasis", "", TypeSet::LAND)
                },
                KeywordSet::EMPTY,
                &[],
            ),
            card(
                BARE,
                face("Bare", "", TypeSet::LAND),
                KeywordSet::EMPTY,
                &[],
            ),
            card(
                SAND,
                face("Sand", "{0}", TypeSet::ENCHANTMENT),
                KeywordSet::EMPTY,
                SANDS,
            ),
            card(
                TIDE,
                FaceDef {
                    mandatory_additional_costs: &[baylee_cards_dsl::CostPart::ReturnToHand(
                        &Filter::YOUR_LAND,
                    )],
                    ..face("Tide", "{0}", TypeSet::SORCERY)
                },
                KeywordSet::EMPTY,
                TIDES,
            ),
        ],
        [Seat::with(mine).holding(&[TIDE]), Seat::default()],
    );
    to_main(&mut engine, me());
    engine
}

/// Answers the question which land goes back, then lets everything resolve.
fn give_back(engine: &mut Bench, land: u32) {
    let land = objects(engine, ZoneLocation::Battlefield, land)[0];
    if matches!(engine.pending(), Pending::ChooseCards { .. }) {
        engine
            .apply(
                me(),
                PlayerAction::ChooseObjects {
                    objects: vec![land],
                },
            )
            .expect("the land pays");
    }
    settle(engine, me());
    assert!(
        engine
            .state()
            .zones
            .contains(land, ZoneLocation::Hand(me()))
    );
}

/// An ability and a spell ask alike, each of the land it returned.
#[test]
fn the_returned_land_is_asked_about() {
    for (returned, gained) in [(OASIS, 1), (BARE, 10)] {
        let mut engine = table(&[SAGE, OASIS, BARE]);
        let sage = the(&engine, ZoneLocation::Battlefield, SAGE);
        activate(&mut engine, me(), sage, 0);
        give_back(&mut engine, returned);
        assert_eq!(life(&engine, me()), 20 + gained);

        let mut engine = table(&[OASIS, BARE]);
        let tide = the(&engine, ZoneLocation::Hand(me()), TIDE);
        engine
            .apply(me(), PlayerAction::CastSpell { card: tide })
            .expect("a land can go back");
        give_back(&mut engine, returned);
        assert_eq!(life(&engine, me()), 20 + gained);
    }
}

/// It is asked as it last was on the battlefield: a type it had only there
/// counts, though the card in the hand has none (CR 608.2h).
#[test]
fn a_type_it_had_only_on_the_battlefield_counts() {
    let mut engine = table(&[SAGE, BARE, SAND]);
    let sage = the(&engine, ZoneLocation::Battlefield, SAGE);
    activate(&mut engine, me(), sage, 0);
    give_back(&mut engine, BARE);
    let bare = the(&engine, ZoneLocation::Hand(me()), BARE);
    assert_eq!(
        engine
            .state()
            .object(bare)
            .expect("in hand")
            .characteristics()
            .subtypes,
        SubtypeSet::EMPTY
    );
    assert_eq!(life(&engine, me()), 21);
}
