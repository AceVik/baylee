//! Airbend (`Effect::Airbend`, CR 701.65a), played by cards nobody printed.
//!
//! - The card goes to exile, and its owner, not the player who airbent it,
//!   may cast it from there for {2} instead of its mana cost, at the time
//!   such a spell may be cast.
//! - That is over once it left exile: exiled again by something else, it
//!   stays there.
//! - A land stays in exile, a token ceases to be.
//! - "All other creatures" are those that aren't the one chosen, and all of
//!   them when none was.
//! - All of them leave at once: each still sees the others go (CR 603.10a).

use super::*;
use baylee_cards_dsl::{Filter, MoveSubject, TargetSpec, Trigger, ZoneSel, spell};

const BREEZE: u32 = 7550;
const WYRM: u32 = 7551;
const ISLE: u32 = 7552;
const GALE: u32 = 7553;
const VOID: u32 = 7554;
const PURSE: u32 = 7555;
/// Gains its controller 1 life when another creature leaves.
const KIN: u32 = 7636;

static BREEZE_ABILITIES: &[AbilityDef] = &[spell!(
    &[Effect::Airbend {
        what: MoveSubject::Target(TargetSpec::Object(&Filter::Any)),
    }],
    targets = Some(TargetReq::one(TargetSpec::Object(&Filter::Any)))
)];
static OTHERS: Filter = Filter::And(&[Filter::CREATURE, Filter::Not(&Filter::Reference)]);
static GALE_ABILITIES: &[AbilityDef] = &[spell!(
    &[Effect::Airbend {
        what: MoveSubject::AllInZone {
            zone: ZoneSel::Battlefield,
            filter: &OTHERS,
        },
    }],
    targets = Some(TargetReq::up_to(TargetSpec::Object(&Filter::CREATURE), 1))
)];
static VOID_ABILITIES: &[AbilityDef] = &[spell!(
    &[Effect::exile(TargetSpec::Object(&Filter::Any))],
    targets = Some(TargetReq::one(TargetSpec::Object(&Filter::Any)))
)];
static KIN_ABILITIES: &[AbilityDef] = &[baylee_cards_dsl::triggered!(
    Trigger::LeavesBattlefield(&Filter::ANOTHER_CREATURE),
    &[Effect::gain_life(1)]
)];
static PURSE_ABILITIES: &[AbilityDef] = &[free(
    &[Effect::mana(baylee_cards_dsl::ManaColor::Colorless, 2)],
    None,
)];

fn board(mine: &[u32], theirs: &[u32]) -> Bench {
    let instant = |index, name, abilities| {
        card(
            index,
            face(name, "{0}", TypeSet::INSTANT),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    let mut engine = bench_now(
        7_550,
        vec![
            instant(BREEZE, "Breeze", BREEZE_ABILITIES),
            instant(GALE, "Gale", GALE_ABILITIES),
            instant(VOID, "Void", VOID_ABILITIES),
            card(
                WYRM,
                creature_face("Wyrm", "{5}{G}{G}", 7, 7),
                KeywordSet::EMPTY,
                &[],
            ),
            card(
                ISLE,
                face("Isle", "", TypeSet::LAND),
                KeywordSet::EMPTY,
                &[],
            ),
            card(
                KIN,
                creature_face("Kin", "{1}", 1, 1),
                KeywordSet::EMPTY,
                KIN_ABILITIES,
            ),
            card(
                PURSE,
                face("Purse", "{0}", TypeSet::ARTIFACT),
                KeywordSet::EMPTY,
                PURSE_ABILITIES,
            ),
        ],
        [
            Seat::with(mine).holding(&[BREEZE, GALE, VOID]).at(20),
            Seat::with(theirs).at(20),
        ],
    );
    to_main(&mut engine, me());
    engine
}

/// Casts `card` of my hand at `targets` and lets it resolve.
fn cast_at(engine: &mut Bench, card: u32, targets: Vec<ObjectId>) {
    let spell = the(engine, ZoneLocation::Hand(me()), card);
    engine
        .apply(me(), PlayerAction::CastSpell { card: spell })
        .expect("castable");
    if matches!(engine.pending(), Pending::ChooseTargets { .. }) {
        engine
            .apply(
                me(),
                PlayerAction::ChooseTargets {
                    objects: targets,
                    players: vec![],
                },
            )
            .expect("legal targets");
    }
    settle(engine, me());
}

/// Whether `seat`, who holds priority, is offered `card` to cast.
fn offered(engine: &Bench, seat: PlayerId, card: ObjectId) -> bool {
    let (player, legal) = offer(engine);
    player == seat && legal.castable.contains(&card)
}

fn two_mana(engine: &mut Bench, seat: PlayerId) {
    let purse = the(engine, ZoneLocation::Battlefield, PURSE);
    activate(engine, seat, purse, 0);
    settle(engine, seat);
}

#[test]
fn the_owner_casts_it_from_exile_for_two() {
    let mut engine = board(&[], &[WYRM, PURSE]);
    let wyrm = the(&engine, ZoneLocation::Battlefield, WYRM);
    cast_at(&mut engine, BREEZE, vec![wyrm]);
    assert_eq!(the(&engine, ZoneLocation::Exile(them()), WYRM), wyrm);
    assert!(!offered(&engine, me(), wyrm), "it is not mine to cast");

    to_main(&mut engine, them());
    assert!(!offered(&engine, them(), wyrm), "it is not free");
    two_mana(&mut engine, them());
    assert!(offered(&engine, them(), wyrm));
    engine
        .apply(them(), PlayerAction::CastSpell { card: wyrm })
        .expect("for {2}");
    if let Pending::ChooseCastMode { options, .. } = engine.pending().clone() {
        assert_eq!(options.len(), 1, "seven mana are not there");
        engine
            .apply(them(), PlayerAction::ChooseMode(0))
            .expect("the one way");
    }
    settle(&mut engine, them());
    assert_eq!(objects(&engine, ZoneLocation::Battlefield, WYRM).len(), 1);
    let pool = engine.state().players[usize::from(them().get())]
        .mana_pool
        .total();
    assert_eq!(pool, 0, "both mana went into it");
}

#[test]
fn a_card_exiled_a_second_time_by_something_else_stays_there() {
    let mut engine = board(&[WYRM, PURSE], &[]);
    let wyrm = the(&engine, ZoneLocation::Battlefield, WYRM);
    cast_at(&mut engine, BREEZE, vec![wyrm]);
    two_mana(&mut engine, me());
    engine
        .apply(me(), PlayerAction::CastSpell { card: wyrm })
        .expect("my own card");
    settle(&mut engine, me());
    let wyrm = the(&engine, ZoneLocation::Battlefield, WYRM);
    cast_at(&mut engine, VOID, vec![wyrm]);
    two_mana(&mut engine, me());
    let wyrm = the(&engine, ZoneLocation::Exile(me()), WYRM);
    assert!(!offered(&engine, me(), wyrm));
}

#[test]
fn a_land_is_neither_cast_nor_played_from_there() {
    let mut engine = board(&[ISLE, PURSE], &[]);
    let isle = the(&engine, ZoneLocation::Battlefield, ISLE);
    cast_at(&mut engine, BREEZE, vec![isle]);
    two_mana(&mut engine, me());
    let isle = the(&engine, ZoneLocation::Exile(me()), ISLE);
    let (_, legal) = offer(&engine);
    assert!(!legal.castable.contains(&isle) && !legal.lands.contains(&isle));
}

#[test]
fn all_other_creatures_are_those_not_chosen() {
    let mut engine = board(&[WYRM, ISLE], &[WYRM]);
    let mine = objects(&engine, ZoneLocation::Battlefield, WYRM)
        .into_iter()
        .find(|&id| engine.state().object(id).is_some_and(|o| o.owner == me()))
        .expect("mine");
    cast_at(&mut engine, GALE, vec![mine]);
    assert_eq!(
        objects(&engine, ZoneLocation::Battlefield, WYRM),
        vec![mine]
    );
    assert_eq!(objects(&engine, ZoneLocation::Exile(them()), WYRM).len(), 1);
    assert_eq!(objects(&engine, ZoneLocation::Battlefield, ISLE).len(), 1);

    let mut engine = board(&[WYRM], &[WYRM]);
    cast_at(&mut engine, GALE, vec![]);
    assert!(objects(&engine, ZoneLocation::Battlefield, WYRM).is_empty());
}

#[test]
fn they_leave_together() {
    let mut engine = board(&[KIN, KIN, KIN], &[]);
    cast_at(&mut engine, GALE, vec![]);
    assert!(objects(&engine, ZoneLocation::Battlefield, KIN).is_empty());
    assert_eq!(
        life(&engine, me()),
        26,
        "each of the three saw two others go"
    );
}
