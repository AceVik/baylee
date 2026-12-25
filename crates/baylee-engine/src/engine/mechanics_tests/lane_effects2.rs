//! A limit on what a group of targets adds up to
//! (`TargetReq::with_total_at_most`, CR 601.2c, 602.2b, 603.3d, 608.2b): one
//! question per target, each offering what still fits.

mod captured;
mod charms;
mod draw_limit;
mod exiled;
mod faced;
mod first_tap;
mod harness;
mod may_draw;
mod minus_x;
mod modes;
mod moved;
mod next_spell;
mod prepared;
mod spread;

use super::*;
use crate::event::Cause;
use crate::zone::{Zone, ZoneLocation, ZonePosition};
use baylee_cards_dsl::prelude::{loyalty, modal_triggered, mode, spell, triggered};
use baylee_cards_dsl::{
    Amount, CounterKind, Filter, PlayerRel, TargetMeasure, TargetSpec, Trigger,
};

const SPELL: u32 = 99_700;
const HELPER: u32 = 99_701;
/// Bodies of mana value 0 to 4 at `BODY + mana value`, each with that power.
const BODY: u32 = 99_710;
const WEAK: u32 = 99_720;
const GIANT: u32 = 99_721;

const MINE: TargetSpec = TargetSpec::CardInGraveyard(&Filter::CREATURE, PlayerRel::You);
const RETURN: &[Effect] = &[Effect::GraveyardToBattlefield {
    target: MINE,
    owner_control: false,
    counters: None,
}];

fn bodies() -> Vec<&'static CardDef> {
    const COSTS: [&str; 5] = ["{0}", "{1}", "{2}", "{3}", "{4}"];
    let body = |index, cost, power| {
        card(
            index,
            creature_face("Weighed Body", cost, power, 9),
            KeywordSet::EMPTY,
            &[],
        )
    };
    (0..5_u32)
        .map(|n| body(BODY + n, COSTS[n as usize], n as i16))
        .chain([body(WEAK, "{1}", -1), body(GIANT, "{1}", 11)])
        .collect()
}

/// A game at my main phase where `cards` lie in my graveyard, in that order,
/// `source` is in my hand or in play, and the bodies `against` are theirs.
fn game(
    source: &'static CardDef,
    in_play: bool,
    graveyard: &[u32],
    against: &[u32],
) -> (Bench, Vec<ObjectId>) {
    let mut mine = Seat::with(if in_play { &[SPELL] } else { &[] });
    mine.hand = graveyard.to_vec();
    if !in_play {
        mine.hand.push(SPELL);
    }
    let mut cards = bodies();
    cards.push(source);
    let mut engine = bench(7200, cards, [mine, Seat::with(against)]);
    to_main(&mut engine, me());
    let buried = bury(&mut engine, graveyard);
    (engine, buried)
}

/// Puts these cards of my hand into my graveyard, in that order.
fn bury(engine: &mut Bench, graveyard: &[u32]) -> Vec<ObjectId> {
    let mut buried: Vec<ObjectId> = Vec::new();
    for index in graveyard {
        let id = objects(engine, ZoneLocation::Hand(me()), *index)[0];
        engine
            .state
            .move_object(
                id,
                ZoneLocation::Graveyard(me()),
                ZonePosition::Top,
                Cause::Effect,
            )
            .expect("a card is buried");
        buried.push(id);
    }
    engine.state.refresh_characteristics();
    engine.pending = Pending::Priority {
        player: me(),
        legal: Box::new(engine.compute_legal(me())),
    };
    buried
}

/// The options of the target question, which asks for one more or for none.
#[track_caller]
fn offered(engine: &Bench) -> Vec<ObjectId> {
    let Pending::ChooseTargets {
        options,
        player_options,
        min: 0,
        max: 1,
        ..
    } = engine.pending()
    else {
        panic!("expected one more target, got {:?}", engine.pending())
    };
    assert!(player_options.is_empty());
    options.clone()
}

#[track_caller]
fn choose(engine: &mut Bench, objects: &[ObjectId]) {
    let player = engine.pending().asked().expect("somebody is asked");
    engine
        .apply(
            player,
            PlayerAction::ChooseTargets {
                objects: objects.to_vec(),
                players: vec![],
            },
        )
        .expect("the answer is one that was offered");
}

fn cast(engine: &mut Bench) -> ObjectId {
    let held = the(engine, ZoneLocation::Hand(me()), SPELL);
    engine
        .apply(me(), PlayerAction::CastSpell { card: held })
        .expect("a free spell is cast");
    held
}

fn sorcery(abilities: &'static [AbilityDef]) -> &'static CardDef {
    card(
        SPELL,
        face("Weighing", "{0}", TypeSet::SORCERY),
        KeywordSet::EMPTY,
        abilities,
    )
}

fn permanent(cost: &'static str, abilities: &'static [AbilityDef]) -> &'static CardDef {
    card(
        SPELL,
        face("Scales", cost, TypeSet::ENCHANTMENT),
        KeywordSet::EMPTY,
        abilities,
    )
}

fn zone_of(engine: &Bench, id: ObjectId) -> Zone {
    engine.state().object(id).expect("still an object").zone
}

/// "Return up to three target creature cards with total mana value 3 or less
/// from your graveyard to the battlefield."
static THREE: &[AbilityDef] = &[spell!(
    RETURN,
    targets = Some(
        TargetReq::up_to(MINE, 3).with_total_at_most(TargetMeasure::ManaValue, &Amount::Fixed(3))
    )
)];

#[test]
fn each_question_offers_what_still_fits() {
    let (mut engine, buried) = game(
        sorcery(THREE),
        false,
        &[BODY + 1, BODY + 2, BODY + 3, BODY + 4],
        &[],
    );
    let [one, two, three, four] = buried[..] else {
        panic!("four cards")
    };
    let spell = cast(&mut engine);
    assert_eq!(offered(&engine), [one, two, three], "4 never fits");
    choose(&mut engine, &[two]);
    assert_eq!(offered(&engine), [one], "2 + 3 is past the limit");
    // What does not fit is refused, and the refusal changes nothing.
    let before = engine.snapshot_hash();
    let past = PlayerAction::ChooseTargets {
        objects: vec![three],
        players: vec![],
    };
    assert!(engine.apply(me(), past).is_err());
    assert_eq!(engine.snapshot_hash(), before);
    choose(&mut engine, &[one]);
    let on_stack = engine.state().object(spell).expect("the spell");
    assert_eq!(on_stack.zone, Zone::Stack, "nothing more fits");
    assert_eq!(on_stack.targets[..], [two, one], "one group of targets");
    settle(&mut engine, me());
    for (id, zone) in [
        (one, Zone::Battlefield),
        (two, Zone::Battlefield),
        (three, Zone::Graveyard),
        (four, Zone::Graveyard),
    ] {
        assert_eq!(zone_of(&engine, id), zone);
    }
}

#[test]
fn the_group_ends_with_no_further_target_or_at_its_count() {
    // Four cards of mana value 0 always fit: three is the count.
    let (mut engine, buried) = game(sorcery(THREE), false, &[BODY; 4], &[]);
    let spell = cast(&mut engine);
    for id in &buried[..3] {
        choose(&mut engine, &[*id]);
    }
    let on_stack = engine.state().object(spell).expect("the spell");
    assert_eq!(on_stack.targets[..], buried[..3]);

    for chosen in [0, 1] {
        let (mut engine, buried) = game(sorcery(THREE), false, &[BODY; 4], &[]);
        let spell = cast(&mut engine);
        for id in &buried[..chosen] {
            choose(&mut engine, &[*id]);
        }
        choose(&mut engine, &[]);
        let on_stack = engine.state().object(spell).expect("the spell");
        assert_eq!(on_stack.zone, Zone::Stack);
        assert_eq!(on_stack.targets[..], buried[..chosen]);
    }
    // With nothing that fits nobody is asked.
    let (mut engine, _) = game(sorcery(THREE), false, &[BODY + 4], &[]);
    let spell = cast(&mut engine);
    assert_eq!(zone_of(&engine, spell), Zone::Stack);
    assert!(matches!(engine.pending(), Pending::Priority { .. }));
}

/// "Any number of target creature cards with total power 10 or less": a power
/// below zero counts below zero (CR 107.1b), and makes room.
#[test]
fn a_negative_power_makes_room() {
    static ANY: &[AbilityDef] = &[spell!(
        RETURN,
        targets = Some(
            TargetReq::up_to(MINE, 255)
                .with_total_at_most(TargetMeasure::Power, &Amount::Fixed(10))
        )
    )];
    let (mut engine, buried) = game(sorcery(ANY), false, &[WEAK, GIANT, BODY], &[]);
    let [weak, giant, nought] = buried[..] else {
        panic!("three cards")
    };
    let spell = cast(&mut engine);
    assert_eq!(offered(&engine), [weak, nought], "11 is past 10");
    choose(&mut engine, &[weak]);
    assert_eq!(offered(&engine), [giant, nought], "11 - 1 is not");
    choose(&mut engine, &[giant]);
    choose(&mut engine, &[nought]);
    let on_stack = engine.state().object(spell).expect("the spell");
    assert_eq!(on_stack.targets[..], [weak, giant, nought]);
}

/// A total that has grown past the limit makes the whole group illegal
/// (CR 608.2b); one that has shrunk by an illegal target does not.
#[test]
fn a_total_grown_past_the_limit_makes_every_target_illegal() {
    static ABILITIES: &[AbilityDef] = &[free(
        &[Effect::destroy(TargetSpec::Object(&Filter::CREATURE))],
        Some(
            TargetReq::up_to(TargetSpec::Object(&Filter::CREATURE), 255)
                .with_total_at_most(TargetMeasure::Power, &Amount::Fixed(3)),
        ),
    )];
    static GROW: &[AbilityDef] = &[free(
        &[Effect::AddCounter {
            kind: CounterKind::P1P1,
            amount: Amount::Fixed(1),
        }],
        Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
    )];
    for grow in [false, true] {
        let mut cards = bodies();
        cards.push(permanent("{0}", ABILITIES));
        cards.push(card(
            HELPER,
            face("Grower", "{0}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            GROW,
        ));
        let mut engine = bench(
            7201,
            cards,
            [
                Seat::with(&[SPELL, HELPER]),
                Seat::with(&[BODY + 1, BODY + 2, BODY + 4]),
            ],
        );
        to_main(&mut engine, me());
        let source = the(&engine, ZoneLocation::Battlefield, SPELL);
        let helper = the(&engine, ZoneLocation::Battlefield, HELPER);
        let one = the(&engine, ZoneLocation::Battlefield, BODY + 1);
        let two = the(&engine, ZoneLocation::Battlefield, BODY + 2);
        activate(&mut engine, me(), source, 0);
        assert_eq!(offered(&engine), [one, two]);
        choose(&mut engine, &[one]);
        choose(&mut engine, &[two]);
        if grow {
            activate(&mut engine, me(), helper, 0);
            choose(&mut engine, &[one]);
        }
        settle(&mut engine, me());
        let zone = if grow {
            Zone::Battlefield
        } else {
            Zone::Graveyard
        };
        assert_eq!(zone_of(&engine, one), zone, "grown: {grow}");
        assert_eq!(zone_of(&engine, two), zone, "grown: {grow}");
    }
}

fn announce_x(engine: &mut Bench, x: u32) {
    let Pending::ChooseNumber { player, .. } = engine.pending().clone() else {
        panic!("expected the X, got {:?}", engine.pending())
    };
    engine
        .apply(player, PlayerAction::ChooseNumber(x))
        .expect("an X the board can pay");
}

/// "When this enters, … up to X target creature cards with total mana value X
/// or less": the X of the spell it was (CR 107.3m), for a plain trigger and
/// for the mode of one.
#[test]
fn an_enters_trigger_reads_the_x_of_its_spell() {
    const UP_TO_X: TargetReq =
        TargetReq::up_to_x(MINE).with_total_at_most(TargetMeasure::ManaValue, &Amount::X);
    static PLAIN: &[AbilityDef] = &[triggered!(Trigger::ETB, RETURN, targets = Some(UP_TO_X))];
    static MODAL: &[AbilityDef] = &[modal_triggered!(
        Trigger::ETB,
        &[
            mode!(&[Effect::gain_life(1)]),
            mode!(RETURN, targets = Some(UP_TO_X))
        ]
    )];
    for (abilities, modal) in [(PLAIN, false), (MODAL, true)] {
        let mut mine = Seat::with(&[forest(), forest()]);
        mine.hand = vec![SPELL, BODY, BODY, BODY, BODY + 2, BODY + 3];
        let mut cards = bodies();
        cards.push(permanent("{X}", abilities));
        let mut engine = bench(7202, cards, [mine, Seat::with(&[])]);
        to_main(&mut engine, me());
        for index in [BODY, BODY, BODY, BODY + 2, BODY + 3] {
            let id = objects(&engine, ZoneLocation::Hand(me()), index)[0];
            engine
                .state
                .move_object(
                    id,
                    ZoneLocation::Graveyard(me()),
                    ZonePosition::Top,
                    Cause::Effect,
                )
                .expect("a card is buried");
        }
        engine.state.refresh_characteristics();
        float_all(&mut engine, me());
        cast(&mut engine);
        announce_x(&mut engine, 2);
        walk_until(&mut engine, |e| {
            matches!(
                e.pending(),
                Pending::ChooseTargets { .. } | Pending::ChooseCastMode { .. }
            )
        });
        if modal {
            engine
                .apply(me(), PlayerAction::ChooseMode(1))
                .expect("the second mode");
        }
        let noughts = objects(&engine, ZoneLocation::Graveyard(me()), BODY);
        let two = the(&engine, ZoneLocation::Graveyard(me()), BODY + 2);
        assert_eq!(offered(&engine).len(), 4, "3 is past X = 2");
        choose(&mut engine, &[two]);
        assert_eq!(offered(&engine), noughts);
        // Two targets are X targets, however little the second weighs.
        choose(&mut engine, &[noughts[0]]);
        settle(&mut engine, me());
        assert_eq!(zone_of(&engine, two), Zone::Battlefield, "modal: {modal}");
        assert_eq!(zone_of(&engine, noughts[0]), Zone::Battlefield);
        assert_eq!(zone_of(&engine, noughts[1]), Zone::Graveyard);
    }
}

/// A loyalty ability and a trigger's second instance of "target" ask the same
/// way.
#[test]
fn a_loyalty_ability_and_a_second_instance_ask_the_same_way() {
    const THREE_OR_LESS: TargetReq =
        TargetReq::up_to(MINE, 255).with_total_at_most(TargetMeasure::ManaValue, &Amount::Fixed(3));
    static WALKER: &[AbilityDef] = &[loyalty!(1, RETURN, targets = Some(THREE_OR_LESS))];
    static SECOND: &[AbilityDef] = &[triggered!(
        Trigger::ETB,
        &[Effect::WithSecondTarget(RETURN)],
        targets = Some(TargetReq::one(TargetSpec::AnyOpponent)),
        second_targets = Some(THREE_OR_LESS)
    )];
    let graveyard = [BODY + 1, BODY + 2, BODY + 3];
    let walker = card(
        SPELL,
        FaceDef {
            loyalty: Some(3),
            ..face("Weigher", "{4}", TypeSet::PLANESWALKER)
        },
        KeywordSet::EMPTY,
        WALKER,
    );
    let (mut engine, buried) = game(walker, true, &graveyard, &[]);
    let source = the(&engine, ZoneLocation::Battlefield, SPELL);
    activate(&mut engine, me(), source, 0);
    choose(&mut engine, &[buried[1]]);
    assert_eq!(offered(&engine), [buried[0]]);
    choose(&mut engine, &[buried[0]]);
    settle(&mut engine, me());
    assert_eq!(zone_of(&engine, buried[0]), Zone::Battlefield);
    assert_eq!(zone_of(&engine, buried[1]), Zone::Battlefield);

    let (mut engine, buried) = game(permanent("{0}", SECOND), false, &graveyard, &[]);
    cast(&mut engine);
    walk_until(&mut engine, |e| {
        !matches!(e.pending(), Pending::Priority { .. })
    });
    if matches!(engine.pending(), Pending::ChoosePlayer { .. }) {
        engine
            .apply(me(), PlayerAction::ChoosePlayer(them()))
            .expect("the opponent");
    } else {
        engine
            .apply(
                me(),
                PlayerAction::ChooseTargets {
                    objects: vec![],
                    players: vec![them()],
                },
            )
            .expect("the opponent");
    }
    choose(&mut engine, &[buried[1]]);
    assert_eq!(offered(&engine), [buried[0]]);
    choose(&mut engine, &[]);
    settle(&mut engine, me());
    assert_eq!(zone_of(&engine, buried[0]), Zone::Graveyard);
    assert_eq!(zone_of(&engine, buried[1]), Zone::Battlefield);
}

/// Taking the cast back between two questions leaves nothing of the group.
#[test]
fn a_cast_taken_back_forgets_its_group() {
    let (mut engine, buried) = game(sorcery(THREE), false, &[BODY + 1, BODY + 2], &[]);
    cast(&mut engine);
    choose(&mut engine, &[buried[1]]);
    assert!(engine.target_total.is_some());
    engine
        .apply(me(), PlayerAction::CancelCast)
        .expect("the cast is taken back");
    assert!(engine.target_total.is_none());
    cast(&mut engine);
    assert_eq!(offered(&engine), buried);
}

/// `THREE` on the stack with the first `chosen` of `graveyard` as targets, and
/// "choose new targets for target spell" asking for the first of them.
fn swerved(graveyard: &[u32], chosen: usize) -> (Bench, ObjectId, Vec<ObjectId>) {
    static SWERVE: &[AbilityDef] = &[free(
        &[Effect::ChooseNewTargets],
        Some(TargetReq::one(TargetSpec::Spell(&Filter::Any))),
    )];
    let mut mine = Seat::with(&[HELPER]);
    mine.hand = graveyard.to_vec();
    mine.hand.push(SPELL);
    let mut cards = bodies();
    cards.push(sorcery(THREE));
    cards.push(card(
        HELPER,
        face("Swerver", "{0}", TypeSet::ARTIFACT),
        KeywordSet::EMPTY,
        SWERVE,
    ));
    let mut engine = bench(7203, cards, [mine, Seat::with(&[])]);
    to_main(&mut engine, me());
    let mut buried = Vec::new();
    for index in graveyard {
        let id = the(&engine, ZoneLocation::Hand(me()), *index);
        engine
            .state
            .move_object(
                id,
                ZoneLocation::Graveyard(me()),
                ZonePosition::Top,
                Cause::Effect,
            )
            .expect("a card is buried");
        buried.push(id);
    }
    engine.state.refresh_characteristics();
    let helper = the(&engine, ZoneLocation::Battlefield, HELPER);
    let spell = cast(&mut engine);
    for id in &buried[..chosen] {
        choose(&mut engine, &[*id]);
    }
    if matches!(engine.pending(), Pending::ChooseTargets { .. }) {
        choose(&mut engine, &[]);
    }
    activate(&mut engine, me(), helper, 0);
    choose(&mut engine, &[spell]);
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    (engine, spell, buried)
}

/// New targets are legal as a group too (CR 115.7d).
#[test]
fn new_targets_keep_the_limit() {
    let (mut engine, spell, buried) = swerved(&[BODY, BODY + 1, BODY + 2, BODY + 3], 2);
    let slot = |engine: &Bench| {
        let Pending::ChooseTargets { options, min, .. } = engine.pending().clone() else {
            panic!("expected a new target, got {:?}", engine.pending())
        };
        (min, options)
    };
    assert_eq!(slot(&engine), (0, buried[1..].to_vec()));
    choose(&mut engine, &[buried[3]]);
    // 3 + 1 is past the limit: the second has to move, and only to the 0
    // the first gave up.
    assert_eq!(slot(&engine), (1, vec![buried[0]]));
    choose(&mut engine, &[buried[0]]);
    let on_stack = engine.state().object(spell).expect("the spell");
    assert_eq!(on_stack.targets[..], [buried[3], buried[0]]);
}

/// With no 0 to move to, what leaves no room for the other is not offered.
#[test]
fn a_new_target_leaves_room_for_the_others() {
    let (mut engine, spell, buried) = swerved(&[BODY + 1, BODY + 2, BODY + 3], 2);
    let Pending::ChooseTargets { options, min, .. } = engine.pending().clone() else {
        panic!("expected a new target, got {:?}", engine.pending())
    };
    assert_eq!((min, options), (0, vec![buried[1]]), "3 + 1 is past 3");
    // The first stays, and 1 + 3 is past the limit too: nothing to ask.
    choose(&mut engine, &[]);
    assert!(!matches!(engine.pending(), Pending::ChooseTargets { .. }));
    let on_stack = engine.state().object(spell).expect("the spell");
    assert_eq!(on_stack.targets[..], buried[..2]);
}

/// "Put a +1/+1 counter on each of them", "they gain haste until end of
/// turn": the cards the instruction before it returned.
#[test]
fn what_follows_reaches_every_returned_card() {
    const EFFECTS: &[Effect] = &[
        RETURN[0],
        Effect::AddCounter {
            kind: CounterKind::P1P1,
            amount: Amount::Fixed(1),
        },
        Effect::PumpTarget {
            power: Amount::Fixed(0),
            toughness: Amount::Fixed(0),
            keywords: KeywordSet::HASTE,
            duration: baylee_cards_dsl::Duration::UntilEndOfTurn,
        },
    ];
    static GIFTED: &[AbilityDef] = &[spell!(
        EFFECTS,
        targets = Some(
            TargetReq::up_to(MINE, 3)
                .with_total_at_most(TargetMeasure::ManaValue, &Amount::Fixed(3))
        )
    )];
    let (mut engine, buried) = game(sorcery(GIFTED), false, &[BODY + 1, BODY + 2], &[]);
    cast(&mut engine);
    choose(&mut engine, &[buried[0]]);
    choose(&mut engine, &[buried[1]]);
    settle(&mut engine, me());
    for (id, power) in buried.iter().zip([1, 2]) {
        let body = engine.state().object(*id).expect("on the battlefield");
        assert_eq!(body.zone, Zone::Battlefield);
        assert_eq!(body.characteristics().power, Some(power + 1));
        assert!(body.characteristics().keywords.contains(KeywordSet::HASTE));
    }
}
