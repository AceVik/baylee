//! "Choose a nonbasic land type" (`Effect::ChooseNonbasicLandType`) and a land
//! that has one (`Filter::HasNonbasicLandType`, CR 205.3i).

use super::*;
use baylee_cards_dsl::{Amount, Filter, TargetSpec, ZoneSel};
use baylee_core::generated::subtypes::land;
use baylee_core::ids::SubtypeId;
use baylee_core::types::{SubtypeSet, SupertypeSet};

const CHOOSER: u32 = 99_702;
const DESERT: u32 = 99_703;
const SWAMP_GATE: u32 = 99_704;
const BARE: u32 = 99_705;

static OF_THAT_TYPE: Filter = Filter::And(&[
    Filter::LAND,
    Filter::ControlledByYou,
    Filter::MatchesChosenTypeOfSource,
]);
static WITH_A_TYPE: Filter = Filter::And(&[Filter::LAND, Filter::HasNonbasicLandType]);

static CHOOSERS: &[AbilityDef] = &[
    // "Choose a nonbasic land type. You gain 1 life for each land you control
    // of that type."
    free(
        &[
            Effect::ChooseNonbasicLandType,
            Effect::GainLife {
                amount: Amount::CountOf {
                    filter: &OF_THAT_TYPE,
                    zone: ZoneSel::Battlefield,
                },
            },
        ],
        None,
    ),
    // "Destroy target land with a nonbasic land type."
    free(
        &[Effect::destroy(TargetSpec::Object(&WITH_A_TYPE))],
        Some(TargetReq::one(TargetSpec::Object(&WITH_A_TYPE))),
    ),
];

fn land_face(name: &'static str, subtypes: &'static [SubtypeId]) -> FaceDef {
    FaceDef {
        subtypes,
        ..face(name, "", TypeSet::LAND)
    }
}

fn table() -> Bench {
    let mut engine = bench_now(
        99_702,
        vec![
            card(
                CHOOSER,
                face("Chooser", "{0}", TypeSet::ENCHANTMENT),
                KeywordSet::EMPTY,
                CHOOSERS,
            ),
            card(
                DESERT,
                land_face("Desert", &[land::DESERT]),
                KeywordSet::EMPTY,
                &[],
            ),
            card(
                SWAMP_GATE,
                // Supertype and type are two questions.
                FaceDef {
                    supertypes: SupertypeSet::BASIC,
                    ..land_face("Swamp Gate", &[land::SWAMP, land::GATE])
                },
                KeywordSet::EMPTY,
                &[],
            ),
            card(BARE, land_face("Bare", &[]), KeywordSet::EMPTY, &[]),
        ],
        [
            Seat::with(&[CHOOSER, DESERT, DESERT, SWAMP_GATE, BARE, forest()]),
            Seat::with(&[DESERT]),
        ],
    );
    to_main(&mut engine, me());
    engine
}

/// Every land type but the five basic ones is offered, and what follows reads
/// the one that was chosen, among the lands of the player it is about.
#[test]
fn the_choice_leaves_out_the_five_basic_types() {
    for (chosen, lands) in [(land::DESERT, 2), (land::GATE, 1), (land::SPHERE, 0)] {
        let mut engine = table();
        let chooser = the(&engine, ZoneLocation::Battlefield, CHOOSER);
        activate(&mut engine, me(), chooser, 0);
        walk_until(&mut engine, |e| {
            matches!(e.pending(), Pending::ChooseSubtype { .. })
        });
        let Pending::ChooseSubtype { player, options } = engine.pending().clone() else {
            unreachable!()
        };
        assert_eq!(player, me());
        let offered = SubtypeSet::from_slice(&options);
        assert_eq!(
            offered.union(SubtypeSet::BASIC_LANDS),
            SubtypeSet::EVERY_LAND_TYPE
        );
        assert!(!offered.intersects(SubtypeSet::BASIC_LANDS));
        assert!(
            engine
                .apply(me(), PlayerAction::ChooseSubtype(land::FOREST))
                .is_err(),
            "Forest is a basic land type"
        );
        engine
            .apply(me(), PlayerAction::ChooseSubtype(chosen))
            .expect("an offered type");
        settle(&mut engine, me());
        assert_eq!(life(&engine, me()), 20 + lands, "{chosen:?}");
    }
}

/// The land types decide, not the basic supertype: a basic Swamp Gate has a
/// nonbasic land type, a land without any type and a Forest have none.
#[test]
fn a_nonbasic_land_type_is_not_a_nonbasic_land() {
    let mut engine = table();
    let chooser = the(&engine, ZoneLocation::Battlefield, CHOOSER);
    activate(&mut engine, me(), chooser, 1);
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("a target is asked for: {:?}", engine.pending())
    };
    let mut expected = objects(&engine, ZoneLocation::Battlefield, DESERT);
    expected.push(the(&engine, ZoneLocation::Battlefield, SWAMP_GATE));
    expected.sort_unstable();
    let mut options = options.clone();
    options.sort_unstable();
    assert_eq!(options, expected);
}
