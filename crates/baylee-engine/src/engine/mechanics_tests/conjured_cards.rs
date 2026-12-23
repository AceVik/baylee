//! "Conjure a card named …" ([`Effect::Conjure`]), played by cards nobody
//! printed.
//!
//! - The new card is a card: it enters as any other does, and is in its
//!   owner's graveyard after it died.
//! - Into a library it goes with a shuffle, and is not drawn.
//! - "For each creature your opponents control" makes one for each, and none
//!   for the creature it may not be attached to (CR 303.4g).

use super::*;
use baylee_cards_dsl::{
    Amount, Conjure, ConjureTo, Filter, Modifier, TargetSpec, Trigger, spell, static_ability,
    triggered,
};
use baylee_core::generated::subtypes::enchantment;
use baylee_core::ids::CardIndex;

const FORGE: u32 = 7609;
const IMP: u32 = 7610;
const STAIN: u32 = 7611;
const OX: u32 = 7612;
const SAINT: u32 = 7613;

const ONE: Amount = Amount::Fixed(1);
static FORGE_ABILITIES: &[AbilityDef] = &[
    free(
        &[Effect::Conjure(&Conjure {
            cards: &[CardIndex::new(IMP)],
            count: ONE,
            to: ConjureTo::Battlefield,
            reveal: false,
        })],
        None,
    ),
    free(
        &[Effect::Conjure(&Conjure {
            cards: &[CardIndex::new(IMP)],
            count: Amount::Fixed(4),
            to: ConjureTo::Library,
            reveal: false,
        })],
        None,
    ),
    free(
        &[Effect::Conjure(&Conjure {
            cards: &[CardIndex::new(IMP), CardIndex::new(STAIN)],
            count: ONE,
            to: ConjureTo::Hand,
            reveal: true,
        })],
        None,
    ),
    free(
        &[Effect::Conjure(&Conjure {
            cards: &[CardIndex::new(STAIN)],
            count: ONE,
            to: ConjureTo::AttachedToEach(&Filter::OPPONENT_CREATURE),
            reveal: false,
        })],
        None,
    ),
    free(&[Effect::destroy_all(&Filter::YOUR_CREATURE)], None),
];
static IMP_ABILITIES: &[AbilityDef] = &[triggered!(Trigger::ETB, &[Effect::gain_life(3)])];
static STAIN_ABILITIES: &[AbilityDef] = &[
    spell!(
        &[Effect::AttachSelf {
            target: TargetSpec::Object(&Filter::CREATURE)
        }],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
    ),
    static_ability!(
        Filter::And(&[Filter::CREATURE, Filter::AttachedToBySource]),
        Modifier::ModifyPT(-1, -1)
    ),
];
static SAINT_ABILITIES: &[AbilityDef] = &[static_ability!(
    Filter::This,
    Modifier::ProtectionFrom(&Filter::ENCHANTMENT)
)];

fn forge(theirs: &[u32]) -> (Bench, ObjectId) {
    let mut engine = bench_now(
        7_609,
        vec![
            card(
                FORGE,
                face("Forge", "{0}", TypeSet::ARTIFACT),
                KeywordSet::EMPTY,
                FORGE_ABILITIES,
            ),
            card(
                IMP,
                creature_face("Imp", "{0}", 1, 1),
                KeywordSet::EMPTY,
                IMP_ABILITIES,
            ),
            card(
                STAIN,
                FaceDef {
                    subtypes: &[enchantment::AURA],
                    ..face("Stain", "{0}", TypeSet::ENCHANTMENT)
                },
                KeywordSet::EMPTY,
                STAIN_ABILITIES,
            ),
            card(OX, creature_face("Ox", "{0}", 2, 4), KeywordSet::EMPTY, &[]),
            card(
                SAINT,
                creature_face("Saint", "{0}", 2, 2),
                KeywordSet::EMPTY,
                SAINT_ABILITIES,
            ),
        ],
        [Seat::with(&[FORGE]).at(20), Seat::with(theirs).at(20)],
    );
    to_main(&mut engine, me());
    let forge = the(&engine, ZoneLocation::Battlefield, FORGE);
    (engine, forge)
}

fn use_it(engine: &mut Bench, forge: ObjectId, index: u32) {
    activate(engine, me(), forge, index);
    settle(engine, me());
}

#[test]
fn a_conjured_creature_enters_and_dies_as_a_card() {
    let (mut engine, forge) = forge(&[]);
    use_it(&mut engine, forge, 0);
    let imp = the(&engine, ZoneLocation::Battlefield, IMP);
    assert!(
        engine
            .state()
            .object(imp)
            .is_some_and(crate::object::GameObject::is_card)
    );
    assert_eq!(life(&engine, me()), 23, "it entered");
    use_it(&mut engine, forge, 4);
    assert_eq!(
        objects(&engine, ZoneLocation::Graveyard(me()), IMP).len(),
        1,
        "no token: it stays where it went"
    );
}

#[test]
fn cards_are_conjured_into_a_library_and_a_hand() {
    let (mut engine, forge) = forge(&[]);
    let library = |engine: &Bench| engine.state().zones.list(ZoneLocation::Library(me())).len();
    let before = library(&engine);
    use_it(&mut engine, forge, 1);
    assert_eq!(library(&engine), before + 4);
    let there = objects(&engine, ZoneLocation::Library(me()), IMP);
    assert_eq!(there.len(), 4);
    let list = engine.state().zones.list(ZoneLocation::Library(me()));
    assert_ne!(list[list.len() - 4..], there[..], "the library is shuffled");
    use_it(&mut engine, forge, 2);
    let hand = |index| objects(&engine, ZoneLocation::Hand(me()), index).len();
    assert_eq!(hand(IMP) + hand(STAIN), 1, "one of the two");
}

#[test]
fn an_aura_is_conjured_for_each_creature_that_may_wear_it() {
    let (mut engine, forge) = forge(&[OX, SAINT, OX]);
    use_it(&mut engine, forge, 3);
    let auras = objects(&engine, ZoneLocation::Battlefield, STAIN);
    let hosts: Vec<ObjectId> = auras
        .iter()
        .filter_map(|&id| engine.state().object(id)?.attached_to)
        .collect();
    let mut oxen = objects(&engine, ZoneLocation::Battlefield, OX);
    oxen.sort();
    let mut hosts = hosts;
    hosts.sort();
    assert_eq!(hosts, oxen, "one each, and none on the Saint");
    for player in [me(), them()] {
        for zone in [
            ZoneLocation::OutsideGame(player),
            ZoneLocation::Graveyard(player),
        ] {
            assert!(objects(&engine, zone, STAIN).is_empty());
        }
    }
}
