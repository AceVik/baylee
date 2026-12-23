//! Readings of new cards that put instructions together nobody had put
//! together before, each played once.
//!
//! - "Target artifact or creature with mana value 1 or greater's owner
//!   shuffles it into their library, then discovers X, where X is its mana
//!   value": the owner discovers, for the value it had (CR 608.2h).
//! - "When this enters, it explores X times": X is what was paid for it
//!   (CR 107.3m), and each time a new card is looked at.
//! - "Each land you control becomes the basic land type of your choice".

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_cards_dsl::{Amount, Filter, PlayerRel, TargetSpec, Trigger, spell};

const JUSTICE: u32 = 7632;
const OGRE: u32 = 7633;
const DELVER: u32 = 7634;
const FLASK: u32 = 7635;

static JUSTICE_ABILITIES: &[AbilityDef] = &[spell!(
    &[
        Effect::ShuffleTargetsIntoOwnersLibraries,
        Effect::AsPlayer {
            who: PlayerRel::OwnerOfTarget,
            effects: &[Effect::DiscoverAmount {
                mana_value: Amount::TargetCmc,
            }],
        },
    ],
    targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
)];
static DELVER_ABILITIES: &[AbilityDef] = &[baylee_cards_dsl::triggered!(
    Trigger::ETB,
    &[Effect::Repeat {
        times: Amount::X,
        effects: &[Effect::Explore {
            target: TargetSpec::ThisObject,
        }],
    }]
)];
static FLASK_ABILITIES: &[AbilityDef] = &[free(
    &[
        Effect::ChooseBasicLandType,
        Effect::BecomeChosenBasicLandType {
            target: TargetSpec::Object(&Filter::YOUR_LAND),
            duration: baylee_cards_dsl::Duration::UntilEndOfTurn,
        },
    ],
    None,
)];

fn board(mine: &[u32], hand: &[u32], theirs: &[u32]) -> Bench {
    let mut engine = bench_now(
        7_632,
        vec![
            card(
                JUSTICE,
                face("Justice", "{0}", TypeSet::SORCERY),
                KeywordSet::EMPTY,
                JUSTICE_ABILITIES,
            ),
            card(
                OGRE,
                creature_face("Ogre", "{2}{G}", 3, 3),
                KeywordSet::EMPTY,
                &[],
            ),
            card(
                DELVER,
                creature_face("Delver", "{X}", 1, 1),
                KeywordSet::EMPTY,
                DELVER_ABILITIES,
            ),
            card(
                FLASK,
                face("Flask", "{0}", TypeSet::ARTIFACT),
                KeywordSet::EMPTY,
                FLASK_ABILITIES,
            ),
        ],
        [
            Seat::with(mine).holding(hand).at(20),
            Seat::with(theirs).at(20),
        ],
    );
    to_main(&mut engine, me());
    engine
}

#[test]
fn the_owner_discovers_for_the_value_it_had() {
    let mut engine = board(&[], &[JUSTICE], &[OGRE]);
    let ogre = the(&engine, ZoneLocation::Battlefield, OGRE);
    let spell = the(&engine, ZoneLocation::Hand(me()), JUSTICE);
    engine
        .apply(me(), PlayerAction::CastSpell { card: spell })
        .expect("castable");
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![ogre],
                players: vec![],
            },
        )
        .expect("a legal target");
    // Their library is lands and the card that was shuffled into it.
    walk_until(&mut engine, |e| {
        !matches!(e.pending(), Pending::Priority { .. }) || e.state().zones.stack_is_empty()
    });
    let asked = match engine.pending() {
        Pending::Priority { .. } => panic!("nobody discovered anything"),
        Pending::YesNo { player, .. } | Pending::ChooseCastMode { player, .. } => *player,
        other => panic!("another question: {other:?}"),
    };
    assert_eq!(asked, them(), "its owner, not the caster");
    assert_eq!(the(&engine, ZoneLocation::Exile(them()), OGRE), ogre);
}

#[test]
fn it_explores_once_for_each_mana_paid_for_x() {
    let lands = [forest(), forest(), forest(), forest()];
    for x in [0u32, 1, 3] {
        let mut engine = board(&lands, &[DELVER], &[]);
        float_all(&mut engine, me());
        let before = engine.state().zones.list(ZoneLocation::Hand(me())).len();
        let delver = the(&engine, ZoneLocation::Hand(me()), DELVER);
        engine
            .apply(me(), PlayerAction::CastSpell { card: delver })
            .expect("castable");
        engine
            .apply(me(), PlayerAction::ChooseNumber(x))
            .expect("so much is there");
        settle(&mut engine, me());
        the(&engine, ZoneLocation::Battlefield, DELVER);
        assert_eq!(
            engine.state().zones.list(ZoneLocation::Hand(me())).len() - (before - 1),
            x as usize,
            "each time the land on top is put into the hand, x = {x}"
        );
    }
}

#[test]
fn every_land_of_mine_has_the_chosen_type() {
    let mut engine = board(&[FLASK, forest(), forest()], &[], &[forest()]);
    let flask = the(&engine, ZoneLocation::Battlefield, FLASK);
    activate(&mut engine, me(), flask, 0);
    walk_until(&mut engine, |e| {
        !matches!(e.pending(), Pending::Priority { .. })
    });
    let Pending::ChooseSubtype { options, .. } = engine.pending().clone() else {
        panic!("which type: {:?}", engine.pending());
    };
    let island = baylee_core::generated::subtypes::land::ISLAND;
    assert!(options.contains(&island));
    engine
        .apply(me(), PlayerAction::ChooseSubtype(island))
        .expect("a basic land type");
    settle(&mut engine, me());
    let islands: Vec<PlayerId> = objects(&engine, ZoneLocation::Battlefield, forest())
        .into_iter()
        .filter_map(|id| engine.state().object(id))
        .filter(|land| land.characteristics().subtypes.contains(island))
        .map(|land| land.controller)
        .collect();
    assert_eq!(islands, [me(), me()]);
}
