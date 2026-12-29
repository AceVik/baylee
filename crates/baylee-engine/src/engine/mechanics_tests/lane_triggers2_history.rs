//! "If you've scried or surveilled this turn", "if you cycled two or more
//! cards this turn" (`Amount::TimesDoneThisTurn`) and "if this spell is the
//! first spell you've cast this game" (`Condition::FirstSpellOfGame`),
//! against made-up cards.
use super::lane_triggers2_events::finish;
use super::*;
use baylee_cards_dsl::{
    ActivationZone, AltCondition, AlternativeCost, Amount, Condition, Cost, Filter, Find, Modifier,
    PlayerRel, TurnDeed, activated, cost, loyalty, spell, static_ability,
};

const READER: u32 = 99_780;
const ACTOR: u32 = 99_781;
const WHEEL: u32 = 99_782;
const MIMIC: u32 = 99_783;
const BONES: u32 = 99_784;
const ECHO: u32 = 99_785;
const WALKER: u32 = 99_786;
const HELLO: u32 = 99_787;
const CHATTER: u32 = 99_788;
const KEEN: u32 = 99_789;
const RISER: u32 = 99_790;
const MANY: u32 = 99_791;

const fn times(who: PlayerRel, deeds: &'static [TurnDeed]) -> Amount {
    Amount::TimesDoneThisTurn(who, deeds)
}
const LOOKS: Amount = times(PlayerRel::You, &[TurnDeed::Scry, TurnDeed::Surveil]);
const RIVALS_LOOKS: Amount = times(
    PlayerRel::EachOpponent,
    &[TurnDeed::Scry, TurnDeed::Surveil],
);
const CYCLES: Amount = times(PlayerRel::You, &[TurnDeed::Cycle]);
const FROM_GRAVES: Amount = times(
    PlayerRel::You,
    &[TurnDeed::CastFromGraveyard, TurnDeed::ActivateInGraveyard],
);
const LOYALTIES: Amount = times(PlayerRel::You, &[TurnDeed::ActivateLoyalty]);

const READ_LOOKS: u32 = 0;
const READ_RIVALS: u32 = 1;
const READ_CYCLES: u32 = 2;
const READ_GRAVES: u32 = 3;
const READ_LOYALTIES: u32 = 4;
const IF_LOOKED: u32 = 5;
static READS: &[AbilityDef] = &[
    free(&[Effect::GainLife { amount: LOOKS }], None),
    free(
        &[Effect::GainLife {
            amount: RIVALS_LOOKS,
        }],
        None,
    ),
    free(&[Effect::GainLife { amount: CYCLES }], None),
    free(
        &[Effect::GainLife {
            amount: FROM_GRAVES,
        }],
        None,
    ),
    free(&[Effect::GainLife { amount: LOYALTIES }], None),
    activated!(
        Cost::FREE,
        &[Effect::gain_life(1)],
        condition = Some(Condition::AmountAtLeast(LOOKS, 1))
    ),
];

const SCRY: u32 = 0;
const SCRY_NONE: u32 = 1;
const SURVEIL: u32 = 2;
const SURVEIL_NONE: u32 = 3;
static ACTS: &[AbilityDef] = &[
    free(&[Effect::scry(1)], None),
    free(&[Effect::scry(0)], None),
    free(&[Effect::surveil(1)], None),
    free(&[Effect::surveil(0)], None),
];

static CYCLING: &[AbilityDef] = &[activated!(
    cost!(DiscardSelf),
    &[Effect::draw(1)],
    zone = ActivationZone::Hand
)];
/// Discards itself from the hand as well, and is no cycling ability.
static TRANSMUTING: &[AbilityDef] = &[activated!(
    cost!(DiscardSelf),
    &[Effect::SearchLibrary {
        filter: &Filter::Any,
        finds: &[Find::HAND],
        optional: false,
    }],
    zone = ActivationZone::Hand,
    timing = ActivationTiming::SorcerySpeed
)];
static LEFTOVERS: &[AbilityDef] = &[
    activated!(
        cost!(ExileSelf),
        &[Effect::gain_life(0)],
        zone = ActivationZone::Graveyard
    ),
    free(&[Effect::gain_life(0)], None),
];
static UNEARTHED: &[AbilityDef] = &[AbilityDef::Unearth { cost: Cost::FREE }];
static ENCORED: &[AbilityDef] = &[AbilityDef::Encore { cost: Cost::FREE }];
static SHARPENS: &[AbilityDef] = &[static_ability!(
    Filter::This,
    Modifier::AddKeyword(KeywordSet::DEATHTOUCH),
    condition = Some(Condition::AmountAtLeast(
        times(PlayerRel::You, &[TurnDeed::Surveil]),
        1
    ))
)];
static NOTHING: &[AbilityDef] = &[spell!(&[Effect::gain_life(0)])];
static PLUS: &[AbilityDef] = &[loyalty!(1, &[Effect::gain_life(0)])];

static FREE_AT_FIRST: &[AlternativeCost] = &[AlternativeCost {
    cost: Cost::FREE,
    condition: AltCondition::If(&Condition::FirstSpellOfGame),
}];
static GREETS: &[AbilityDef] = &[spell!(&[Effect::IfCondition {
    condition: Condition::FirstSpellOfGame,
    then: &[Effect::gain_life(5)],
    otherwise: &[Effect::gain_life(1)],
}])];

fn cards() -> Vec<&'static CardDef> {
    let plain = |index, face, abilities| card(index, face, KeywordSet::EMPTY, abilities);
    let artifact = |name| face(name, "{0}", TypeSet::ARTIFACT);
    let instant = |name, cost| face(name, cost, TypeSet::INSTANT);
    vec![
        plain(READER, artifact("Reader"), READS),
        plain(ACTOR, artifact("Actor"), ACTS),
        plain(WHEEL, instant("Wheel", "{9}"), CYCLING),
        plain(MIMIC, instant("Mimic", "{9}"), TRANSMUTING),
        plain(BONES, creature_face("Bones", "{9}", 1, 1), LEFTOVERS),
        plain(
            ECHO,
            FaceDef {
                rare: rare(FaceRare {
                    flashback: Some(ManaCost::ZERO),
                    ..FaceRare::NONE
                }),
                ..instant("Echo", "{0}")
            },
            NOTHING,
        ),
        plain(
            WALKER,
            FaceDef {
                loyalty: Some(3),
                ..face("Walker", "{0}", TypeSet::PLANESWALKER)
            },
            PLUS,
        ),
        plain(
            HELLO,
            FaceDef {
                alternative_costs: FREE_AT_FIRST,
                ..instant("Hello", "{1}")
            },
            GREETS,
        ),
        plain(CHATTER, instant("Chatter", "{0}"), NOTHING),
        plain(KEEN, creature_face("Keen", "{0}", 2, 3), SHARPENS),
        plain(RISER, creature_face("Riser", "{9}", 1, 1), UNEARTHED),
        plain(MANY, creature_face("Many", "{9}", 1, 1), ENCORED),
    ]
}

fn board<const N: usize>(seed: u64, seats: [Seat; N]) -> Bench {
    let mut engine = bench(seed, cards(), seats);
    to_main(&mut engine, me());
    engine
}

/// Activates and lets everything resolve; the life its controller gained.
fn act(engine: &mut Bench, seat: PlayerId, source: u32, ability: u32) -> i32 {
    let before = life(engine, seat);
    let source = objects(engine, ZoneLocation::Battlefield, source)
        .into_iter()
        .find(|&id| {
            engine
                .state()
                .object(id)
                .is_some_and(|object| object.controller == seat)
        })
        .expect("its controller has one");
    activate(engine, seat, source, ability);
    if seat == me() {
        finish(engine);
    } else {
        walk_until(engine, |e| {
            matches!(e.pending(), Pending::Arrange { .. }) || e.state().zones.stack_is_empty()
        });
        if let Pending::Arrange {
            player,
            cards,
            piles,
            ..
        } = engine.pending().clone()
        {
            let piles = crate::choice::default_arrangement(&cards, &piles).expect("legal");
            engine
                .apply(player, PlayerAction::Arrange { piles })
                .expect("the cards stay where they are");
        }
        settle(engine, seat);
    }
    life(engine, seat) - before
}

fn read(engine: &mut Bench, what: u32) -> i32 {
    act(engine, me(), READER, what)
}

fn may_act(engine: &Bench, ability: u32) -> bool {
    let reader = the(engine, ZoneLocation::Battlefield, READER);
    offer(engine).1.abilities.contains(&(reader, ability))
}

/// Scrying and surveilling count together, with no cards neither happens
/// (CR 701.22b, 701.25c), and only what you did counts.
#[test]
fn looks_count_together_and_only_yours() {
    let mut engine = board(780, [Seat::with(&[READER, ACTOR]), Seat::with(&[ACTOR])]);
    act(&mut engine, me(), ACTOR, SCRY_NONE);
    act(&mut engine, me(), ACTOR, SURVEIL_NONE);
    assert_eq!(read(&mut engine, READ_LOOKS), 0, "no card looked at");
    assert!(!may_act(&engine, IF_LOOKED), "not yet");
    act(&mut engine, me(), ACTOR, SCRY);
    assert_eq!(read(&mut engine, READ_LOOKS), 1);
    assert!(may_act(&engine, IF_LOOKED), "having scried");
    act(&mut engine, me(), ACTOR, SURVEIL);
    assert_eq!(read(&mut engine, READ_LOOKS), 2);
    assert_eq!(read(&mut engine, READ_RIVALS), 0, "those were yours");

    // The next turn starts at nothing, and what another player does in it is
    // theirs.
    to_main(&mut engine, them());
    act(&mut engine, them(), ACTOR, SCRY);
    engine
        .apply(them(), PlayerAction::PassPriority)
        .expect("priority moves on");
    assert!(!may_act(&engine, IF_LOOKED), "a turn later, and not you");
    assert_eq!(read(&mut engine, READ_RIVALS), 1);
}

/// "As long as you've surveilled this turn, this creature has deathtouch":
/// the card looked at stays where it was, so nothing but the surveilling
/// itself says that the creature is another one now.
#[test]
fn a_permanent_changes_as_the_deed_is_done_and_back_with_the_turn() {
    let mut engine = board(786, [Seat::with(&[KEEN, ACTOR]), Seat::default()]);
    let deadly = |engine: &Bench| {
        let keen = the(engine, ZoneLocation::Battlefield, KEEN);
        engine.state().object(keen).is_some_and(|o| {
            o.characteristics()
                .keywords
                .contains(KeywordSet::DEATHTOUCH)
        })
    };
    assert!(!deadly(&engine));
    act(&mut engine, me(), ACTOR, SCRY);
    assert!(!deadly(&engine), "scrying is not surveilling");
    act(&mut engine, me(), ACTOR, SURVEIL);
    assert!(deadly(&engine));
    to_main(&mut engine, them());
    assert!(!deadly(&engine), "that was last turn");
}

/// "Cycled" is activating a cycling ability (CR 702.29c), not every ability
/// that discards its card.
#[test]
fn cycled_cards_are_counted_and_transmuted_ones_are_not() {
    let mut engine = board(
        781,
        [
            Seat::with(&[READER]).holding(&[WHEEL, WHEEL, MIMIC]),
            Seat::default(),
        ],
    );
    for expected in 1..=2 {
        let wheel = objects(&engine, ZoneLocation::Hand(me()), WHEEL)[0];
        activate(&mut engine, me(), wheel, 0);
        finish(&mut engine);
        assert_eq!(read(&mut engine, READ_CYCLES), expected);
    }
    let mimic = the(&engine, ZoneLocation::Hand(me()), MIMIC);
    activate(&mut engine, me(), mimic, 0);
    for _ in 0..20 {
        if let Pending::ChooseCards {
            player, options, ..
        } = engine.pending().clone()
        {
            engine
                .apply(
                    player,
                    PlayerAction::ChooseObjects {
                        objects: vec![options[0]],
                    },
                )
                .expect("a card is found");
            break;
        }
        let pending = engine.pending().clone();
        assert!(walk_past(&mut engine, &pending), "unexpected {pending:?}");
    }
    finish(&mut engine);
    assert_eq!(
        read(&mut engine, READ_CYCLES),
        2,
        "transmuting is not cycling"
    );
}

/// A spell cast from a graveyard and an ability activated there count; the
/// same card cast from a hand and an ability used on the battlefield do not.
#[test]
fn deeds_in_a_graveyard_are_counted_by_where_they_began() {
    let mut engine = board(
        782,
        [
            Seat::with(&[READER, BONES]).holding(&[ECHO]),
            Seat::default(),
        ],
    );
    act(&mut engine, me(), BONES, 1);
    let echo = the(&engine, ZoneLocation::Hand(me()), ECHO);
    cast(&mut engine, me(), echo);
    finish(&mut engine);
    assert_eq!(read(&mut engine, READ_GRAVES), 0, "from the hand");
    let echo = the(&engine, ZoneLocation::Graveyard(me()), ECHO);
    cast(&mut engine, me(), echo);
    finish(&mut engine);
    assert_eq!(read(&mut engine, READ_GRAVES), 1, "with flashback");

    let bones = the(&engine, ZoneLocation::Battlefield, BONES);
    engine
        .dev_state_mut(me())
        .expect("dev commands")
        .move_object(
            bones,
            ZoneLocation::Graveyard(me()),
            crate::zone::ZonePosition::Top,
            crate::event::Cause::Effect,
        )
        .expect("it dies");
    // The board changed under the open priority: ask for it again.
    act(&mut engine, me(), READER, READ_LOOKS);
    let bones = the(&engine, ZoneLocation::Graveyard(me()), BONES);
    activate(&mut engine, me(), bones, 0);
    finish(&mut engine);
    assert_eq!(
        read(&mut engine, READ_GRAVES),
        2,
        "its cost took it out of the graveyard, and it was activated there"
    );
}

/// Unearth and encore are activated in a graveyard (CR 702.84a, 702.141a).
#[test]
fn unearth_and_encore_are_activated_in_a_graveyard() {
    let mut engine = board(784, [Seat::with(&[READER, RISER, MANY]), Seat::default()]);
    for (done, card) in [RISER, MANY].into_iter().enumerate() {
        let creature = the(&engine, ZoneLocation::Battlefield, card);
        engine
            .dev_state_mut(me())
            .expect("dev commands")
            .move_object(
                creature,
                ZoneLocation::Graveyard(me()),
                crate::zone::ZonePosition::Top,
                crate::event::Cause::Effect,
            )
            .expect("it dies");
        // The board changed under the open priority: ask for it again.
        assert_eq!(read(&mut engine, READ_GRAVES), i32::try_from(done).unwrap());
        let creature = the(&engine, ZoneLocation::Graveyard(me()), card);
        activate(&mut engine, me(), creature, 0);
        finish(&mut engine);
        assert_eq!(
            read(&mut engine, READ_GRAVES),
            i32::try_from(done + 1).unwrap(),
            "{card}"
        );
    }
}

#[test]
fn loyalty_abilities_are_counted() {
    let mut engine = board(783, [Seat::with(&[READER, WALKER]), Seat::default()]);
    assert_eq!(read(&mut engine, READ_LOYALTIES), 0);
    act(&mut engine, me(), WALKER, 0);
    assert_eq!(read(&mut engine, READ_LOYALTIES), 1);
}

fn cast(engine: &mut Bench, seat: PlayerId, card: ObjectId) {
    engine
        .apply(seat, PlayerAction::CastSpell { card })
        .expect("the offered card is cast");
}

fn castable(engine: &Bench, card: ObjectId) -> bool {
    offer(engine).1.castable.contains(&card)
}

/// The first spell of the game is free and stays the first while another one
/// answers it; the second Hello is neither.
#[test]
fn the_first_spell_of_the_game_is_known_by_its_casting() {
    let mut engine = board(
        784,
        [
            Seat::default().holding(&[HELLO, HELLO, CHATTER]),
            Seat::default().holding(&[CHATTER]),
        ],
    );
    let hellos = objects(&engine, ZoneLocation::Hand(me()), HELLO);
    assert!(castable(&engine, hellos[0]), "free, with no mana at all");
    cast(&mut engine, me(), hellos[0]);
    assert!(!castable(&engine, hellos[1]), "one has been cast");
    let chatter = the(&engine, ZoneLocation::Hand(me()), CHATTER);
    cast(&mut engine, me(), chatter);
    finish(&mut engine);
    assert_eq!(life(&engine, me()), 25, "it was the first");
    assert!(!castable(&engine, hellos[1]));
}

/// Another player's first spell is theirs, and yours is over for the whole
/// game, not for the turn.
#[test]
fn every_player_has_one_first_spell_in_a_game() {
    let mut engine = board(
        785,
        [
            Seat::with(&[forest(), forest()]).holding(&[HELLO, CHATTER]),
            Seat::default().holding(&[HELLO]),
        ],
    );
    let chatter = the(&engine, ZoneLocation::Hand(me()), CHATTER);
    cast(&mut engine, me(), chatter);
    finish(&mut engine);
    to_main(&mut engine, them());
    let theirs = the(&engine, ZoneLocation::Hand(them()), HELLO);
    assert!(castable(&engine, theirs), "their first");
    cast(&mut engine, them(), theirs);
    settle(&mut engine, them());
    assert_eq!(life(&engine, them()), 25);
    to_main(&mut engine, me());
    let mine = the(&engine, ZoneLocation::Hand(me()), HELLO);
    assert!(!castable(&engine, mine), "no mana, and not the first");
    float_all(&mut engine, me());
    cast(&mut engine, me(), mine);
    finish(&mut engine);
    assert_eq!(life(&engine, me()), 21, "paid for, and the second");
}
