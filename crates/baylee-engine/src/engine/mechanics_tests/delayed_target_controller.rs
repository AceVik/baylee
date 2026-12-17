//! `TriggerRemember::TargetController` (CR 603.7c, CR 608.2h): a delayed
//! trigger made by an instruction that countered its target still knows who
//! controlled that spell — Arcane Denial's "Its controller may draw up to two
//! cards at the beginning of the next turn's upkeep" — and binds that player
//! as the delayed ability's `PlayerRel::EventPlayer`, played here by a probe
//! nobody printed: "{0}: Counter target spell. At the beginning of the next
//! turn's upkeep, its controller gains 3 life."

use super::*;
use baylee_cards_dsl::{
    Amount, DelayedStep, DelayedTriggerWhen, Filter, PlayerRel, TargetSpec, TriggerRemember,
};

const DENIER: u32 = 7700;
const BEAR: u32 = 7701;

static DENIER_ABILITIES: &[AbilityDef] = &[free(
    &[
        Effect::CounterTargetSpell,
        Effect::RegisterDelayedTrigger {
            when: DelayedTriggerWhen::AtStep {
                step: DelayedStep::Upkeep,
                whose: None,
                this_turn_only: false,
                recurring: false,
            },
            condition: None,
            targets: None,
            remember: TriggerRemember::TargetController,
            effects: &[Effect::GainLifeFor {
                amount: Amount::Fixed(3),
                who: PlayerRel::EventPlayer,
            }],
        },
    ],
    Some(TargetReq::one(TargetSpec::Spell(&Filter::Any))),
)];

fn denier_bench() -> Bench {
    let defs: Vec<&'static CardDef> = vec![
        card(
            DENIER,
            face("Denier", "{0}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            DENIER_ABILITIES,
        ),
        card(
            BEAR,
            creature_face("Zero Bear", "{0}", 2, 2),
            KeywordSet::EMPTY,
            &[],
        ),
    ];
    bench(
        7700,
        defs,
        [Seat::with(&[DENIER]), Seat::default().holding(&[BEAR])],
    )
}

/// The other seat casts a creature on its turn; this seat counters it with
/// the probe. At the next turn's upkeep (this seat's) the countered spell's
/// controller gains the life: not the delayed trigger's controller, not the
/// active player. Nothing happens in the turn the probe resolved.
#[test]
fn a_delayed_trigger_remembers_the_countered_spells_controller() {
    let mut engine = denier_bench();
    to_main(&mut engine, them());
    let bear = the(&engine, ZoneLocation::Hand(them()), BEAR);
    engine
        .apply(them(), PlayerAction::CastSpell { card: bear })
        .expect("a {0} creature is cast");
    engine.apply(them(), PlayerAction::PassPriority).unwrap();

    let denier = the(&engine, ZoneLocation::Battlefield, DENIER);
    activate(&mut engine, me(), denier, 0);
    let spell = the(&engine, ZoneLocation::Stack, BEAR);
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![spell],
                players: vec![],
            },
        )
        .expect("the bear spell is a legal target");
    settle(&mut engine, them());
    assert_eq!(
        objects(&engine, ZoneLocation::Graveyard(them()), BEAR).len(),
        1,
        "the bear was countered"
    );

    let (mine, theirs) = (life(&engine, me()), life(&engine, them()));
    assert_eq!(
        engine.state().delayed.len(),
        1,
        "one delayed trigger, for the one controller"
    );

    to_main(&mut engine, me());
    assert_eq!(life(&engine, them()), theirs + 3, "its controller gained 3");
    assert_eq!(life(&engine, me()), mine, "the probe's controller did not");
}

/// "Its controller", not its owner: the other seat's bear spell, under this
/// seat's control while it is on the stack, is countered by the probe; the
/// life goes to the controller, who here is also the probe's.
#[test]
fn the_remembered_player_is_the_spells_controller_not_its_owner() {
    let mut engine = denier_bench();
    to_main(&mut engine, them());
    let bear = the(&engine, ZoneLocation::Hand(them()), BEAR);
    engine
        .apply(them(), PlayerAction::CastSpell { card: bear })
        .expect("a {0} creature is cast");
    let spell = the(&engine, ZoneLocation::Stack, BEAR);
    // A control change of a spell on the stack (Commandeer's shape), made by
    // the harness.
    engine
        .dev_state_mut(them())
        .expect("the harness may set up")
        .object_mut(spell)
        .expect("the spell")
        .set_controller(me());
    engine.refresh_offer();
    engine.apply(them(), PlayerAction::PassPriority).unwrap();

    let denier = the(&engine, ZoneLocation::Battlefield, DENIER);
    activate(&mut engine, me(), denier, 0);
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![spell],
                players: vec![],
            },
        )
        .expect("the bear spell is a legal target");
    settle(&mut engine, them());
    assert_eq!(
        objects(&engine, ZoneLocation::Graveyard(them()), BEAR).len(),
        1
    );

    let (mine, theirs) = (life(&engine, me()), life(&engine, them()));
    to_main(&mut engine, me());
    assert_eq!(
        life(&engine, me()),
        mine + 3,
        "the spell's controller gained 3"
    );
    assert_eq!(life(&engine, them()), theirs, "its owner did not");
}
