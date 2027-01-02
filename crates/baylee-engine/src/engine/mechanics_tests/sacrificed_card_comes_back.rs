//! "Whenever you sacrifice a permanent, put that card onto the battlefield at
//! the beginning of your next end step": the card is looked for in the public
//! zone it went to (`MoveSubject::EventObjectWhereItWent`, CR 400.7).

use super::*;
use baylee_cards_dsl::prelude::static_ability;
use baylee_cards_dsl::{
    DamagedByScope, DelayedStep, DelayedTriggerWhen, Duration, Filter, Modifier, MoveSubject,
    PlayerRel, ReplacementRule, Trigger, TriggerRemember, cost, triggered,
};

const RETURNS: u32 = 99_740;
const ALTAR: u32 = 99_741;
const RELIC: u32 = 99_742;
const VOID: u32 = 99_743;
const THIEF: u32 = 99_744;

static RETURN: &[AbilityDef] = &[triggered!(
    Trigger::Sacrificed {
        who: PlayerRel::You,
        filter: &Filter::ARTIFACT
    },
    &[Effect::RegisterDelayedTrigger {
        when: DelayedTriggerWhen::AtStep {
            step: DelayedStep::EndStep,
            whose: Some(PlayerRel::You),
            this_turn_only: false,
            recurring: false
        },
        condition: None,
        targets: None,
        remember: TriggerRemember::EventObject,
        effects: &[Effect::MoveAndModify {
            subject: MoveSubject::EventObjectWhereItWent,
            expected_origin: None,
            blink: false,
            owner_control: false,
            tapped: false,
            face: None,
            counters: None,
            modifiers: &[],
            duration: Duration::Indefinitely,
            attach_source: false,
            when_source_leaves: None
        }]
    }]
)];
static SACRIFICES: &[AbilityDef] = &[paid(cost!(Sacrifice(&Filter::ARTIFACT)), &[], None)];
/// "If a card would be put into a graveyard, exile it instead."
static EXILES: &[AbilityDef] = &[AbilityDef::Replacement(
    ReplacementRule::ExileInsteadOfGraveyard {
        filter: &Filter::Any,
        origin: None,
        owner: None,
        controller_lki: None,
        damaged_by: DamagedByScope::Any,
        link_to_source: false,
        counter: None,
    },
)];
/// "You control each artifact."
static TAKES: &[AbilityDef] = &[static_ability!(Filter::ARTIFACT, Modifier::GainControl)];

fn table(mine: &[u32], theirs: &[u32]) -> Bench {
    let plain = |index, name, types, abilities| {
        card(
            index,
            face(name, "{0}", types),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    let mut engine = bench_now(
        740,
        vec![
            plain(RETURNS, "Returns", TypeSet::ENCHANTMENT, RETURN),
            plain(ALTAR, "Altar", TypeSet::ENCHANTMENT, SACRIFICES),
            plain(RELIC, "Relic", TypeSet::ARTIFACT, &[]),
            plain(VOID, "Void", TypeSet::ENCHANTMENT, EXILES),
            plain(THIEF, "Thief", TypeSet::ENCHANTMENT, TAKES),
        ],
        [Seat::with(mine), Seat::with(theirs)],
    );
    to_main(&mut engine, me());
    engine
}

/// The Relic is sacrificed and the trigger that will return it is set up.
fn sacrifice(engine: &mut Bench) -> ObjectId {
    let relic = the(engine, ZoneLocation::Battlefield, RELIC);
    let altar = the(engine, ZoneLocation::Battlefield, ALTAR);
    activate(engine, me(), altar, 0);
    if matches!(engine.pending(), Pending::ChooseCards { .. }) {
        engine
            .apply(
                me(),
                PlayerAction::ChooseObjects {
                    objects: vec![relic],
                },
            )
            .expect("the Relic pays");
    }
    settle(engine, me());
    relic
}

fn through_my_end_step(engine: &mut Bench) {
    walk_until(engine, |e| {
        holds_priority_in(e, me(), crate::turn::Step::End) && e.state().zones.stack_is_empty()
    });
}

fn zone_of(engine: &Bench, id: ObjectId) -> Zone {
    engine.state().object(id).expect("it exists").zone
}

/// From the graveyard, and from exile when it was sent there instead.
#[test]
fn a_sacrificed_card_is_found_where_it_went() {
    for (void, went) in [(false, Zone::Graveyard), (true, Zone::Exile)] {
        let mut mine = vec![RETURNS, ALTAR, RELIC];
        mine.extend(void.then_some(VOID));
        let mut engine = table(&mine, &[]);
        let relic = sacrifice(&mut engine);
        assert_eq!(zone_of(&engine, relic), went);
        through_my_end_step(&mut engine);
        assert_eq!(zone_of(&engine, relic), Zone::Battlefield);
    }
}

/// A card that moved on is another object, also when it is back where it was.
#[test]
fn a_sacrificed_card_that_moved_on_stays() {
    for (then, ends) in [
        (vec![ZoneLocation::Exile(me())], Zone::Exile),
        (
            vec![ZoneLocation::Hand(me()), ZoneLocation::Graveyard(me())],
            Zone::Graveyard,
        ),
    ] {
        let mut engine = table(&[RETURNS, ALTAR, RELIC], &[]);
        let relic = sacrifice(&mut engine);
        for to in then {
            engine
                .state
                .move_object(
                    relic,
                    to,
                    crate::zone::ZonePosition::Top,
                    crate::event::Cause::Effect,
                )
                .expect("it moves");
        }
        through_my_end_step(&mut engine);
        assert_eq!(zone_of(&engine, relic), ends);
    }
}

/// Without `owner_control` the card enters under the control of the player
/// whose ability it is, whoever owns it.
#[test]
fn another_players_card_comes_back_to_me() {
    let mut engine = table(&[RETURNS, ALTAR, THIEF], &[RELIC]);
    let relic = sacrifice(&mut engine);
    let thief = the(&engine, ZoneLocation::Battlefield, THIEF);
    move_to_graveyard(&mut engine, me(), thief);
    assert_eq!(zone_of(&engine, relic), Zone::Graveyard);
    through_my_end_step(&mut engine);
    let object = engine.state().object(relic).expect("it exists");
    assert_eq!(
        (object.zone, object.owner, object.controller),
        (Zone::Battlefield, them(), me())
    );
}
