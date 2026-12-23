//! "Exile target creature. Return that card to the battlefield under its
//! owner's control with a +1/+1 counter on it at the beginning of the next
//! end step."

use super::*;
use baylee_cards_dsl::{
    Amount, CounterKind, DelayedStep, DelayedTriggerWhen, Duration, Filter, MoveSubject,
    TargetSpec, TokenDef, TriggerRemember, ZoneRef, ZoneSel, activated,
};

const GATE: u32 = 99_890;
const BEAR: u32 = 99_891;

const AWAY: u32 = 0;
const TOKEN: u32 = 1;
const FETCH: u32 = 2;

static CUB: TokenDef = TokenDef {
    name: "Cub",
    types: TypeSet::CREATURE,
    power: Some(1),
    toughness: Some(1),
    ..TokenDef::DEFAULT
};

static GATES: &[AbilityDef] = &[
    activated!(
        Cost::FREE,
        &[
            Effect::exile(TargetSpec::Object(&Filter::CREATURE)),
            Effect::RegisterDelayedTrigger {
                when: DelayedTriggerWhen::AtStep {
                    step: DelayedStep::EndStep,
                    whose: None,
                    this_turn_only: false,
                    recurring: false,
                },
                condition: None,
                targets: None,
                remember: TriggerRemember::EachExiledThisWay,
                effects: &[Effect::MoveAndModify {
                    subject: MoveSubject::Target(TargetSpec::EventObject),
                    expected_origin: Some(ZoneRef::Exile),
                    blink: false,
                    owner_control: true,
                    tapped: false,
                    face: None,
                    counters: Some((CounterKind::P1P1, Amount::Fixed(1))),
                    modifiers: &[],
                    duration: Duration::Indefinitely,
                    attach_source: false,
                    when_source_leaves: None,
                }],
            },
        ],
        target = Some(TargetSpec::Object(&Filter::CREATURE))
    ),
    activated!(Cost::FREE, &[Effect::CreateToken { token: &CUB }]),
    // Puts every exiled card onto the battlefield at once.
    activated!(
        Cost::FREE,
        &[Effect::MoveAndModify {
            subject: MoveSubject::AllInZone {
                zone: ZoneSel::ExileAll,
                filter: &Filter::Any,
            },
            expected_origin: None,
            blink: false,
            owner_control: true,
            tapped: false,
            face: None,
            counters: None,
            modifiers: &[],
            duration: Duration::Indefinitely,
            attach_source: false,
            when_source_leaves: None,
        }]
    ),
];

fn board(seed: u64) -> (Bench, ObjectId) {
    let none = KeywordSet::EMPTY;
    let cards = vec![
        card(GATE, face("Gate", "{0}", TypeSet::ARTIFACT), none, GATES),
        card(BEAR, creature_face("Bear", "{1}{G}", 2, 2), none, &[]),
    ];
    let mut engine = bench(seed, cards, [Seat::with(&[GATE]), Seat::with(&[BEAR])]);
    to_main(&mut engine, me());
    let gate = the(&engine, ZoneLocation::Battlefield, GATE);
    (engine, gate)
}

fn send_away(engine: &mut Bench, gate: ObjectId, creature: ObjectId) {
    activate(engine, me(), gate, AWAY);
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![creature],
                players: vec![],
            },
        )
        .expect("a legal target");
    settle(engine, me());
}

/// The +1/+1 counters and the controller of each creature there is.
fn creatures(engine: &Bench) -> Vec<(u32, PlayerId)> {
    let state = engine.state();
    let all = state.zones.list(ZoneLocation::Battlefield);
    all.iter()
        .filter_map(|&id| state.object(id))
        .filter(|o| o.characteristics().types.contains(TypeSet::CREATURE))
        .map(|o| (u32::from(o.counters.get(CounterKind::P1P1)), o.controller))
        .collect()
}

fn to_end_step(engine: &mut Bench) {
    walk_until(engine, |e| e.state().turn.step == crate::turn::Step::End);
    settle(engine, me());
}

#[test]
fn it_comes_back_with_a_counter_to_its_owner() {
    let (mut engine, gate) = board(880);
    let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
    send_away(&mut engine, gate, bear);
    assert_eq!(creatures(&engine), []);
    to_end_step(&mut engine);
    assert_eq!(creatures(&engine), [(1, them())]);
}

/// The delayed ability is about the card as it was in exile (CR 603.7c).
#[test]
fn a_card_that_left_exile_meanwhile_gets_nothing() {
    let (mut engine, gate) = board(881);
    let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
    send_away(&mut engine, gate, bear);
    activate(&mut engine, me(), gate, FETCH);
    settle(&mut engine, me());
    assert_eq!(creatures(&engine), [(0, them())]);
    to_end_step(&mut engine);
    assert_eq!(creatures(&engine), [(0, them())]);
}

/// A token that left the battlefield does not come back (CR 111.8).
#[test]
fn a_token_does_not_come_back() {
    let (mut engine, gate) = board(882);
    activate(&mut engine, me(), gate, TOKEN);
    settle(&mut engine, me());
    let token = {
        let state = engine.state();
        let all = state.zones.list(ZoneLocation::Battlefield);
        *all.iter()
            .find(|&&id| state.object(id).is_some_and(|o| o.card.is_none()))
            .expect("the token")
    };
    send_away(&mut engine, gate, token);
    to_end_step(&mut engine);
    assert_eq!(creatures(&engine), [(0, them())], "only the bear");
}
