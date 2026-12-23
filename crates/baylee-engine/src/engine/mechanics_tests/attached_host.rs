//! "Sacrifice this Aura: Return enchanted creature to its owner's hand",
//! "Exile enchanted creature", "shuffle enchanted creature into its owner's
//! library": the permanent is the one the source is attached to, or was as it
//! left (CR 608.2h).

use super::*;
use crate::zone::Zone;
use baylee_cards_dsl::{Filter, LibraryPlace, TargetReq, TargetSpec, cost};
use baylee_core::generated::subtypes::artifact;

const DRIVER: u32 = 99_811;
const CHAIN: u32 = 99_812;
const BEAR: u32 = 99_813;

const PERMANENT: TargetSpec = TargetSpec::Object(&Filter::Another);
const HOST: &Filter = &Filter::AttachedToBySource;

const BOUNCE: u32 = 0;
const EXILE: u32 = 1;
const SHUFFLE: u32 = 2;
const LAST_SHUFFLE: u32 = 3;
static CHAINED: &[AbilityDef] = &[
    paid(
        cost!(SacrificeSelf),
        &[Effect::ReturnAllToHand {
            filter: HOST,
            opponents_only: false,
        }],
        None,
    ),
    free(
        &[Effect::ExileAll {
            filter: HOST,
            linked: false,
        }],
        None,
    ),
    free(
        &[Effect::PutInLibrary {
            card: TargetSpec::Object(HOST),
            departed: false,
            place: LibraryPlace::Shuffled,
        }],
        None,
    ),
    paid(
        cost!(SacrificeSelf),
        &[Effect::PutInLibrary {
            card: TargetSpec::Object(HOST),
            departed: false,
            place: LibraryPlace::Shuffled,
        }],
        None,
    ),
];
static DRIVE: &[AbilityDef] = &[free(
    &[Effect::Destroy {
        target: PERMANENT,
        no_regen: false,
    }],
    Some(TargetReq::exactly(PERMANENT, 1)),
)];

/// A chain on the first of two bears.
fn table(seed: u64) -> (Bench, ObjectId, [ObjectId; 2]) {
    let plain = |index, face, abilities| card(index, face, KeywordSet::EMPTY, abilities);
    let chain = FaceDef {
        subtypes: &[artifact::EQUIPMENT],
        ..face("Chain", "{0}", TypeSet::ARTIFACT)
    };
    let mut engine = bench_now(
        seed,
        vec![
            plain(DRIVER, face("Driver", "{0}", TypeSet::ARTIFACT), DRIVE),
            plain(CHAIN, chain, CHAINED),
            plain(BEAR, creature_face("Bear", "{0}", 2, 2), &[]),
        ],
        [Seat::with(&[DRIVER, CHAIN]), Seat::with(&[BEAR, BEAR])],
    );
    to_main(&mut engine, me());
    let chain = the(&engine, ZoneLocation::Battlefield, CHAIN);
    let [bear, other] = objects(&engine, ZoneLocation::Battlefield, BEAR)[..] else {
        panic!("two bears are on the battlefield");
    };
    engine
        .state
        .object_mut(chain)
        .expect("the chain is there")
        .attached_to = Some(bear);
    (engine, chain, [bear, other])
}

/// The owner's library, top first or last, but always the same way round.
fn library(engine: &Bench) -> Vec<ObjectId> {
    let library = ZoneLocation::Library(them());
    engine.state().zones.list(library).clone()
}

fn zones(engine: &Bench, bears: [ObjectId; 2]) -> [Option<Zone>; 2] {
    bears.map(|bear| engine.state().object(bear).map(|bear| bear.zone))
}

#[test]
fn a_source_sacrificed_for_the_ability_still_names_its_host() {
    let (mut engine, chain, bears) = table(871);
    activate(&mut engine, me(), chain, BOUNCE);
    settle(&mut engine, me());
    assert_eq!(
        zones(&engine, bears),
        [Some(Zone::Hand), Some(Zone::Battlefield)]
    );
}

/// The source is destroyed in response. Before rules revision 6 the ability
/// then found nothing.
#[test]
fn a_source_destroyed_in_response_still_names_its_host() {
    for (revision, zone) in [(5, Zone::Battlefield), (6, Zone::Exile)] {
        let (mut engine, chain, bears) = table(872);
        engine.state.rules_revision = revision;
        activate(&mut engine, me(), chain, EXILE);
        let driver = the(&engine, ZoneLocation::Battlefield, DRIVER);
        activate(&mut engine, me(), driver, 0);
        engine
            .apply(
                me(),
                PlayerAction::ChooseTargets {
                    objects: vec![chain],
                    players: vec![],
                },
            )
            .expect("the chain is a target");
        settle(&mut engine, me());
        assert_eq!(
            zones(&engine, bears),
            [Some(zone), Some(Zone::Battlefield)],
            "revision {revision}"
        );
    }
}

#[test]
fn the_host_is_shuffled_into_its_owners_library() {
    let (mut engine, chain, bears) = table(873);
    let before = library(&engine);
    activate(&mut engine, me(), chain, SHUFFLE);
    settle(&mut engine, me());
    assert_eq!(
        zones(&engine, bears),
        [Some(Zone::Library), Some(Zone::Battlefield)]
    );
    let rest: Vec<ObjectId> = library(&engine)
        .into_iter()
        .filter(|card| *card != bears[0])
        .collect();
    assert_eq!(rest.len(), before.len());
    assert_ne!(rest, before, "the library was shuffled");
}

/// The host is destroyed in response: it stays in the graveyard, and its
/// owner shuffles all the same (CR 701.24c).
#[test]
fn a_host_that_is_gone_leaves_a_shuffled_library() {
    let (mut engine, chain, bears) = table(874);
    let before = library(&engine);
    activate(&mut engine, me(), chain, LAST_SHUFFLE);
    let driver = the(&engine, ZoneLocation::Battlefield, DRIVER);
    activate(&mut engine, me(), driver, 0);
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![bears[0]],
                players: vec![],
            },
        )
        .expect("the bear is a target");
    settle(&mut engine, me());
    assert_eq!(
        zones(&engine, bears),
        [Some(Zone::Graveyard), Some(Zone::Battlefield)]
    );
    let after = library(&engine);
    assert_eq!(after.len(), before.len());
    assert_ne!(after, before, "the library was shuffled");
}
