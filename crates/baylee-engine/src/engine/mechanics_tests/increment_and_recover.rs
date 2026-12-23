//! Increment (`Condition::EventManaSpentAboveStats`, CR 702.191a) and recover
//! (CR 702.59a) in the words the reader writes them.

use super::*;
use baylee_cards_dsl::prelude::{activated, cost, spell, triggered};
use baylee_cards_dsl::{
    Amount, Condition, CounterKind, Filter, PlayerRel, TargetSpec, Trigger, TriggerZone,
};
use baylee_core::mana::ManaColor;

const PUPIL: u32 = 9801;
const CHARM: u32 = 9802;
const GRAND_CHARM: u32 = 9803;
const SCROLL: u32 = 9804;
const BEAR: u32 = 9805;
const KNIFE: u32 = 9806;
const STORM: u32 = 9807;
const RISEN: u32 = 9808;
const NULL: u32 = 9809;

static YOURS: Filter = Filter::ControlledByYou;
static PUPIL_AB: &[AbilityDef] = &[triggered!(
    Trigger::SpellCast(&YOURS),
    &[Effect::AddCounter {
        kind: CounterKind::P1P1,
        amount: Amount::Fixed(1)
    }],
    condition = Some(Condition::EventManaSpentAboveStats)
)];
static DYING: Filter = Filter::And(&[Filter::CREATURE, Filter::OwnedByYou, Filter::Another]);
static RECOVER: AbilityDef = triggered!(
    Trigger::Dies(&DYING),
    &[Effect::PlayerMayPayManaEachThenElse {
        player: PlayerRel::You,
        each: ManaCost::parse("{1}{G}"),
        times: Amount::Fixed(1),
        paid: &[Effect::bounce(TargetSpec::ThisObject)],
        unpaid: &[Effect::ExileSource],
    }],
    zone = TriggerZone::Graveyard
);
static SCROLL_AB: &[AbilityDef] = &[spell!(&[Effect::gain_life(1)]), RECOVER];
static RISEN_AB: &[AbilityDef] = &[RECOVER];
static CHARM_AB: &[AbilityDef] = &[spell!(&[Effect::gain_life(1)])];
static NULL_AB: &[AbilityDef] = &[spell!(
    &[Effect::CounterTargetSpell],
    targets = Some(baylee_cards_dsl::TargetReq::one(TargetSpec::Spell(
        &Filter::Any
    )))
)];
static KNIFE_AB: &[AbilityDef] = &[activated!(
    cost!("{0}"),
    &[Effect::destroy(TargetSpec::Object(&Filter::CREATURE))],
    targets = Some(baylee_cards_dsl::TargetReq::one(TargetSpec::Object(
        &Filter::CREATURE
    )))
)];
static STORM_AB: &[AbilityDef] = &[activated!(
    cost!("{0}"),
    &[Effect::DestroyAll {
        filter: &Filter::CREATURE,
        no_regen: false
    }]
)];

fn board(mine: &[u32], hand: &[u32], theirs: &[u32]) -> Bench {
    let artifact = |index, name, abilities| {
        card(
            index,
            face(name, "{0}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    let instant = |index, name, mana, abilities| {
        card(
            index,
            face(name, mana, TypeSet::INSTANT),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    let cards = vec![
        card(
            PUPIL,
            creature_face("Pupil", "{1}", 1, 3),
            KeywordSet::EMPTY,
            PUPIL_AB,
        ),
        instant(CHARM, "Charm", "{1}", CHARM_AB),
        instant(GRAND_CHARM, "Grand Charm", "{2}", CHARM_AB),
        instant(SCROLL, "Scroll", "{1}", SCROLL_AB),
        instant(NULL, "Null", "{0}", NULL_AB),
        card(
            BEAR,
            creature_face("Bear", "{1}", 2, 2),
            KeywordSet::EMPTY,
            &[],
        ),
        card(
            RISEN,
            creature_face("Risen", "{1}", 2, 2),
            KeywordSet::EMPTY,
            RISEN_AB,
        ),
        artifact(KNIFE, "Knife", KNIFE_AB),
        artifact(STORM, "Storm", STORM_AB),
    ];
    let mut engine = bench(
        9_801,
        cards,
        [Seat::with(mine).holding(hand), Seat::with(theirs)],
    );
    to_main(&mut engine, me());
    engine
}

fn cast(engine: &mut Bench, index: u32) -> ObjectId {
    let spell = the(engine, ZoneLocation::Hand(me()), index);
    engine
        .apply(me(), PlayerAction::CastSpell { card: spell })
        .expect("castable");
    spell
}

fn counters(engine: &Bench) -> u16 {
    let pupil = the(engine, ZoneLocation::Battlefield, PUPIL);
    engine
        .state()
        .object(pupil)
        .unwrap()
        .counters
        .get(CounterKind::P1P1)
}

/// Two mana is more than its power and not more than its toughness, one mana
/// is neither, and mana spent on another player's spell is not asked about.
#[test]
fn increment_compares_the_mana_spent_with_either_stat() {
    let mut engine = board(&[PUPIL], &[CHARM, GRAND_CHARM], &[]);
    add_pool(&mut engine, me(), ManaColor::Green, 3);
    cast(&mut engine, CHARM);
    settle(&mut engine, me());
    assert_eq!(counters(&engine), 0);
    cast(&mut engine, GRAND_CHARM);
    settle(&mut engine, me());
    assert_eq!(counters(&engine), 1);
}

/// The ability resolves though the spell has left the stack.
#[test]
fn increment_outlives_the_spell() {
    let mut engine = board(&[PUPIL], &[GRAND_CHARM, NULL], &[]);
    add_pool(&mut engine, me(), ManaColor::Green, 2);
    let charm = cast(&mut engine, GRAND_CHARM);
    cast(&mut engine, NULL);
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![charm],
                players: vec![],
            },
        )
        .expect("a spell to counter");
    settle(&mut engine, me());
    assert_eq!(engine.state().object(charm).unwrap().zone, Zone::Graveyard);
    assert_eq!(counters(&engine), 1);
}

fn aim(engine: &mut Bench, source: u32, at: ObjectId) {
    let source = the(engine, ZoneLocation::Battlefield, source);
    activate(engine, me(), source, 0);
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

/// Passes until the payment is offered and answers it; whether it was.
fn answer(engine: &mut Bench, pay: bool) -> bool {
    for _ in 0..12 {
        match engine.pending().clone() {
            Pending::YesNo { player, .. } => {
                engine.apply(player, PlayerAction::YesNo(pay)).unwrap();
                settle(engine, me());
                return true;
            }
            Pending::Priority { player, .. } if !engine.state().zones.stack_is_empty() => {
                engine.apply(player, PlayerAction::PassPriority).unwrap();
            }
            _ => return false,
        }
    }
    false
}

#[test]
fn recover_returns_the_card_when_paid_and_exiles_it_when_not() {
    for (pay, mana, zone) in [
        (true, 2, Zone::Hand),
        (false, 2, Zone::Exile),
        (true, 0, Zone::Exile),
    ] {
        let mut engine = board(&[KNIFE, BEAR], &[SCROLL], &[]);
        let scroll = the(&engine, ZoneLocation::Hand(me()), SCROLL);
        move_to_graveyard(&mut engine, me(), scroll);
        add_pool(&mut engine, me(), ManaColor::Green, mana);
        let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
        aim(&mut engine, KNIFE, bear);
        answer(&mut engine, pay);
        settle(&mut engine, me());
        assert_eq!(engine.state().object(scroll).unwrap().zone, zone);
    }
}

/// Another player's creature goes to another graveyard, and a creature that
/// dies together with the card does not find it in the graveyard.
#[test]
fn recover_hears_only_what_joins_it_there() {
    let mut engine = board(&[KNIFE], &[SCROLL], &[BEAR]);
    let scroll = the(&engine, ZoneLocation::Hand(me()), SCROLL);
    move_to_graveyard(&mut engine, me(), scroll);
    let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
    aim(&mut engine, KNIFE, bear);
    assert!(!answer(&mut engine, true));
    assert_eq!(engine.state().object(scroll).unwrap().zone, Zone::Graveyard);

    // It was not there right before they died (CR 603.10a); games from before
    // revision 6 took what died first for being there.
    for (revision, asked) in [(6, false), (5, true)] {
        let mut engine = board(&[STORM, RISEN, BEAR], &[], &[]);
        engine.state.rules_revision = revision;
        let risen = the(&engine, ZoneLocation::Battlefield, RISEN);
        let storm = the(&engine, ZoneLocation::Battlefield, STORM);
        activate(&mut engine, me(), storm, 0);
        assert_eq!(answer(&mut engine, false), asked, "revision {revision}");
        let zone = engine.state().object(risen).unwrap().zone;
        assert_eq!(zone == Zone::Graveyard, !asked, "revision {revision}");
    }
}
