//! Cards kept in exile: playable only while something is so, turned into a
//! graveyard when nobody has played them, and playable from the graveyard a
//! mill has put them into.

use super::*;
use crate::event::Cause;
use crate::zone::ZonePosition;
use baylee_cards_dsl::{
    Amount, Condition, CounterKind, DelayedStep, Duration, ExilePermission, Filter, MoveSubject,
    PlayWindow, PlayerRel, TargetSpec, ZoneSel, spell,
};

const CARD: u32 = 9960;
const FIELD: u32 = 9961;
const WIZARD: u32 = 9962;
const RELIC: u32 = 9963;
const TALLY: u32 = 9964;

static WITH_A_CREATURE: Condition = Condition::ControlCount(&Filter::CREATURE, 1);

/// "Look at the top two cards of your library and exile them face down. For as
/// long as they remain exiled, you may play them if you control a creature."
static FLAMES: &[AbilityDef] = &[spell!(&[Effect::ExileTopFaceDown {
    who: PlayerRel::You,
    count: Amount::Fixed(2),
    permission: ExilePermission::play(PlayWindow::WhileExiledIf(&WITH_A_CREATURE)),
}])];

/// "Exile the top two cards of your library. Until the beginning of your next
/// upkeep, you may play them. At the beginning of your next upkeep, put each
/// one you haven't played into its owner's graveyard."
static TOTEM: &[AbilityDef] = &[spell!(&[Effect::CaptureAffected {
    first: &[Effect::ExileTop {
        who: PlayerRel::You,
        count: Amount::Fixed(2),
    }],
    then: &[
        Effect::GrantRememberedExilePermission {
            filter: &Filter::Any,
            permission: ExilePermission::play(PlayWindow::UntilYourNextUpkeep),
        },
        Effect::AtStepIfStillExiled {
            step: DelayedStep::Upkeep,
            whose: Some(PlayerRel::You),
            effects: &[Effect::ReturnDelayedExileToGraveyard],
        },
    ],
}])];

/// "Exile the top card of your library. For as long as it remains exiled, you
/// may play it if you have cast a spell this turn."
static SECOND: &[AbilityDef] = &[spell!(&[Effect::CaptureAffected {
    first: &[Effect::ExileTop {
        who: PlayerRel::You,
        count: Amount::Fixed(1),
    }],
    then: &[Effect::GrantRememberedExilePermission {
        filter: &Filter::Any,
        permission: ExilePermission::cast(PlayWindow::WhileExiledIf(
            &Condition::AmountAtLeast(Amount::SpellsCastThisTurn(PlayerRel::You), 1),
        )),
    }],
}])];

/// "Put your choice of a vigilance or a lifelink counter on it", of a card
/// that has just entered.
static CHOSEN: &[AbilityDef] = &[spell!(&[Effect::CaptureAffected {
    first: &[Effect::MoveAndModify {
        subject: MoveSubject::AllInZone {
            zone: ZoneSel::HandYou,
            filter: &Filter::CREATURE,
        },
        expected_origin: None,
        blink: false,
        owner_control: false,
        tapped: false,
        face: None,
        counters: None,
        modifiers: &[],
        duration: Duration::Indefinitely,
        attach_source: false,
        when_source_leaves: None,
    }],
    then: &[Effect::ForEachRemembered {
        filter: &Filter::Any,
        effects: &[Effect::PutCounterChoice {
            target: TargetSpec::EventObject,
            choices: &[CounterKind::Vigilance, CounterKind::Lifelink],
            amount: Amount::Fixed(1),
        }],
    }],
}])];

fn begin(seed: u64, abilities: &'static [AbilityDef], hand: &[u32]) -> Bench {
    let make = |index, face, abilities| card(index, face, KeywordSet::EMPTY, abilities);
    bench_now(
        seed,
        vec![
            make(CARD, face("Rite", "{0}", TypeSet::SORCERY), abilities),
            make(FIELD, face("Field", "", TypeSet::LAND), &[]),
            make(WIZARD, creature_face("Wizard", "{0}", 1, 1), &[]),
            make(RELIC, face("Relic", "{0}", TypeSet::ARTIFACT), &[]),
            make(TALLY, face("Tally", "{0}", TypeSet::ARTIFACT), &[]),
        ],
        [Seat::default().holding(hand), Seat::default()],
    )
}

fn put(engine: &mut Bench, id: ObjectId, zone: ZoneLocation) {
    engine
        .dev_state_mut(me())
        .expect("dev commands")
        .move_object(id, zone, ZonePosition::Top, Cause::Effect)
        .expect("it moves");
}

/// Puts a card of my hand on top of my library.
fn on_top(engine: &mut Bench, index: u32) -> ObjectId {
    let id = the(engine, ZoneLocation::Hand(me()), index);
    put(engine, id, ZoneLocation::Library(me()));
    id
}

fn cast(engine: &mut Bench, index: u32) {
    let spell = the(engine, ZoneLocation::Hand(me()), index);
    engine
        .apply(me(), PlayerAction::CastSpell { card: spell })
        .expect("the spell is offered");
    settle(engine, me());
}

/// Whether I am offered this card now, as a land or as a spell.
fn offered(engine: &Bench, id: ObjectId) -> bool {
    let (seat, legal) = offer(engine);
    assert_eq!(seat, me(), "I hold the priority");
    legal.lands.contains(&id) || legal.castable.contains(&id)
}

fn zone_of(engine: &Bench, id: ObjectId) -> Zone {
    engine.state().object(id).expect("a card stays one").zone
}

/// My next main phase, with the turn of the other player in between.
fn next_turn(engine: &mut Bench) {
    to_main(engine, them());
    to_main(engine, me());
}

// ------------------------------------------- playable while something is so

#[test]
fn cards_exiled_face_down_are_playable_only_while_i_control_a_creature() {
    let mut e = begin(9960, FLAMES, &[CARD, FIELD, RELIC, WIZARD]);
    to_main(&mut e, me());
    let (field, relic) = (on_top(&mut e, FIELD), on_top(&mut e, RELIC));
    cast(&mut e, CARD);
    for id in [field, relic] {
        let hidden = e.state().object(id).expect("exiled");
        assert_eq!(hidden.zone, Zone::Exile);
        assert!(hidden.status.contains(crate::object::Status::FACE_DOWN));
        assert!(!offered(&e, id), "I control no creature");
    }
    cast(&mut e, WIZARD);
    let wizard = the(&e, ZoneLocation::Battlefield, WIZARD);
    assert!(offered(&e, field) && offered(&e, relic));

    // It is no permission of this turn alone, and it comes and goes.
    next_turn(&mut e);
    assert!(offered(&e, field) && offered(&e, relic));
    put(&mut e, wizard, ZoneLocation::Hand(me()));
    next_turn(&mut e);
    assert!(!offered(&e, field) && !offered(&e, relic));
    cast(&mut e, WIZARD);
    assert!(offered(&e, field) && offered(&e, relic));

    e.apply(me(), PlayerAction::CastSpell { card: relic })
        .expect("a card exiled this way is cast");
    settle(&mut e, me());
    assert_eq!(zone_of(&e, relic), Zone::Battlefield);
    // Once it has left exile the right to it is over.
    put(&mut e, relic, ZoneLocation::Exile(me()));
    next_turn(&mut e);
    assert!(!offered(&e, relic) && offered(&e, field));
}

#[test]
fn a_card_is_castable_after_another_spell_of_the_turn() {
    let mut e = begin(9961, SECOND, &[CARD, RELIC, TALLY]);
    to_main(&mut e, me());
    let relic = on_top(&mut e, RELIC);
    cast(&mut e, CARD);
    assert!(offered(&e, relic), "the rite itself was cast this turn");
    next_turn(&mut e);
    assert!(!offered(&e, relic), "no spell yet this turn");
    cast(&mut e, TALLY);
    assert!(offered(&e, relic));
}

// ------------------------------------- what becomes of one nobody played

#[test]
fn an_unplayed_card_goes_to_the_graveyard_in_my_next_upkeep() {
    let mut e = begin(9962, TOTEM, &[CARD, FIELD, RELIC]);
    to_main(&mut e, me());
    let (field, relic) = (on_top(&mut e, FIELD), on_top(&mut e, RELIC));
    cast(&mut e, CARD);
    assert!(offered(&e, field) && offered(&e, relic));
    e.apply(me(), PlayerAction::PlayLand { card: field })
        .expect("a land exiled this way is played");
    // The upkeep of another player is not mine.
    to_main(&mut e, them());
    assert_eq!(zone_of(&e, relic), Zone::Exile);
    to_main(&mut e, me());
    assert_eq!(zone_of(&e, relic), Zone::Graveyard);
    assert_eq!(zone_of(&e, field), Zone::Battlefield);
}

#[test]
fn a_card_that_left_exile_and_came_back_is_not_the_one_that_was_exiled() {
    let mut e = begin(9963, TOTEM, &[CARD, FIELD, RELIC]);
    to_main(&mut e, me());
    let (_, relic) = (on_top(&mut e, FIELD), on_top(&mut e, RELIC));
    cast(&mut e, CARD);
    put(&mut e, relic, ZoneLocation::Hand(me()));
    put(&mut e, relic, ZoneLocation::Exile(me()));
    next_turn(&mut e);
    assert_eq!(zone_of(&e, relic), Zone::Exile);
}

// ------------------------------------------------ a counter of my choice

#[test]
fn a_returned_creature_gets_the_counter_i_choose() {
    let mut e = begin(9964, CHOSEN, &[CARD, WIZARD]);
    to_main(&mut e, me());
    let rite = the(&e, ZoneLocation::Hand(me()), CARD);
    e.apply(me(), PlayerAction::CastSpell { card: rite })
        .expect("the spell is offered");
    walk_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCounterKind { .. })
    });
    let Pending::ChooseCounterKind { player, choices } = e.pending().clone() else {
        unreachable!("walked to the question");
    };
    assert_eq!(player, me());
    assert_eq!(choices, [CounterKind::Vigilance, CounterKind::Lifelink]);
    e.apply(me(), PlayerAction::ChooseCounterKind(CounterKind::Lifelink))
        .expect("a legal choice");
    settle(&mut e, me());
    let wizard = the(&e, ZoneLocation::Battlefield, WIZARD);
    let counters = &e.state().object(wizard).expect("it entered").counters;
    assert_eq!(counters.get(CounterKind::Lifelink), 1);
    assert_eq!(counters.get(CounterKind::Vigilance), 0);
}
