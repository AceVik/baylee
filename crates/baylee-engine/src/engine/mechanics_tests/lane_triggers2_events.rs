//! Moves off the battlefield to somewhere else than the graveyard, taps at one
//! time, one ability for two events, "this ability triggers only once", "when
//! you discard this card", the fourth matching spell of a turn and "isn't
//! prepared", against made-up cards.
use super::*;
use crate::event::Cause;
use baylee_cards_dsl::{
    Condition, DefenderIs, Duration, Filter, PlayerRel, ReplacementRule, StepKind, TargetSlot,
    TargetSpec, TokenDef, Trigger, TriggerEventKind, ZoneRef, spell, triggered,
};
use baylee_core::ids::Defender;

const BEAR: u32 = 99_760;
const LEAVER: u32 = 99_761;
const HANDS: u32 = 99_762;
const DRIVER: u32 = 99_763;
const TAPS: u32 = 99_764;
const LOOKS: u32 = 99_765;
const ONCE: u32 = 99_766;
const KEEPSAKE: u32 = 99_767;
const COUNTS: u32 = 99_768;
const SPARK: u32 = 99_769;
const PUPIL: u32 = 99_770;
const HIGHBORN: u32 = 99_771;
const LESSON: u32 = 99_772;
const AGAIN: u32 = 99_773;
const DEVOTION: u32 = 99_774;

static YOURS: Filter = Filter::And(&[Filter::CREATURE, Filter::ControlledByYou]);
static NOT_DYING: Trigger = Trigger::LeavesBattlefieldTo {
    to: &[
        ZoneRef::Command,
        ZoneRef::Exile,
        ZoneRef::Hand,
        ZoneRef::Library,
    ],
    filter: &YOURS,
};
static LEAVES: &[AbilityDef] = &[triggered!(NOT_DYING, &[Effect::gain_life(1)])];
static TO_HAND: &[AbilityDef] = &[triggered!(
    Trigger::LeavesBattlefieldTo {
        to: &[ZoneRef::Hand],
        filter: &YOURS
    },
    &[Effect::gain_life(10)]
)];
static TOGETHER: &[AbilityDef] = &[triggered!(
    Trigger::OneOrMoreBecomeTapped(&YOURS),
    &[Effect::gain_life(1)]
)];
const LOOK: Trigger = Trigger::AnyOf(&[
    Trigger::Scried {
        who: PlayerRel::You,
    },
    Trigger::Surveilled {
        who: PlayerRel::You,
        first_this_turn: false,
    },
]);
static LOOKING: &[AbilityDef] = &[
    triggered!(LOOK, &[Effect::gain_life(1)], once_per_turn = true),
    triggered!(LOOK, &[Effect::gain_life(10)]),
];
static ONLY_ONCE: &[AbilityDef] = &[triggered!(
    Trigger::OnlyOnce(&Trigger::EntersBattlefield(&YOURS)),
    &[Effect::gain_life(1)]
)];
static KEPT: &[AbilityDef] = &[triggered!(Trigger::DiscardedThis, &[Effect::gain_life(3)])];
static NONCREATURE_SPELL: Filter = Filter::And(&[Filter::NONCREATURE, Filter::ControlledByYou]);
static SECOND: Filter = Filter::And(&[
    NONCREATURE_SPELL,
    Filter::NthMatchingSpellThisTurn(2, &NONCREATURE_SPELL),
]);
static COUNTING: &[AbilityDef] = &[triggered!(
    Trigger::SpellCast(&SECOND),
    &[Effect::gain_life(1)]
)];
/// "If a triggered ability of a permanent you control triggers, that ability
/// triggers an additional time."
static ONCE_MORE: &[AbilityDef] = &[AbilityDef::Replacement(
    ReplacementRule::TriggerMultiplier {
        source_filter: &Filter::ControlledByYou,
        event: TriggerEventKind::Any,
    },
)];
/// "Whenever a permanent is returned to a player's hand, that player discards
/// a card."
static DEVOTED: &[AbilityDef] = &[triggered!(
    Trigger::LeavesBattlefieldTo {
        to: &[ZoneRef::Hand],
        filter: &Filter::Any
    },
    &[Effect::DiscardForPlayers {
        who: PlayerRel::OwnerOfEvent,
        count: 1
    }]
)];
static SPARKING: &[AbilityDef] = &[spell!(&[Effect::scry(0)])];
static STUDIES: &[AbilityDef] = &[
    AbilityDef::Prepared {
        card: CardIndex::new(LESSON),
        face: 0,
    },
    triggered!(
        Trigger::StepBegin {
            step: StepKind::Upkeep,
            whose: PlayerRel::You
        },
        &[Effect::BecomePrepared, Effect::gain_life(1)],
        condition = Some(Condition::SourceMatches(&Filter::Not(&Filter::Prepared)))
    ),
];
static RICHEST: &[AbilityDef] = &[triggered!(
    Trigger::Attacks(&Filter::This),
    &[Effect::gain_life(1)],
    condition = Some(Condition::TriggerOnly(&Condition::PlayerIs(
        PlayerRel::You,
        DefenderIs::Player(PlayerRel::MostLifeOrTied)
    )))
)];

static SOLDIER: TokenDef = TokenDef {
    name: "Soldier",
    types: TypeSet::CREATURE,
    power: Some(1),
    toughness: Some(1),
    ..TokenDef::DEFAULT
};
static ANY_CREATURE: TargetSpec = TargetSpec::Object(&Filter::CREATURE);

/// What the Driver's abilities do, by index.
const BOUNCE_ALL: u32 = 0;
const EXILE_ALL: u32 = 1;
const WRATH: u32 = 2;
const SOLDIERS: u32 = 3;
const STEAL: u32 = 4;
const TAP_ALL: u32 = 5;
const TAP_ONE: u32 = 6;
const SCRY_AND_SURVEIL: u32 = 7;
const DISCARD: u32 = 8;
const RIVALS_DISCARD: u32 = 9;
static DRIVE: &[AbilityDef] = &[
    free(
        &[Effect::ReturnAllToHand {
            filter: &Filter::CREATURE,
            opponents_only: false,
        }],
        None,
    ),
    free(
        &[Effect::ExileAll {
            filter: &Filter::CREATURE,
            linked: false,
        }],
        None,
    ),
    free(&[Effect::destroy_all(&Filter::CREATURE)], None),
    free(
        &[
            Effect::CreateToken { token: &SOLDIER },
            Effect::CreateToken { token: &SOLDIER },
        ],
        None,
    ),
    free(
        &[Effect::GainControlEx {
            target: ANY_CREATURE,
            to: PlayerRel::You,
            duration: Duration::Permanent,
            untap: false,
            haste_until_eot: false,
        }],
        Some(TargetReq::one(ANY_CREATURE)),
    ),
    free(
        &[Effect::TapAll {
            filter: &Filter::CREATURE,
        }],
        None,
    ),
    free(
        &[Effect::TapTargetSlot(TargetSlot::First)],
        Some(TargetReq::one(ANY_CREATURE)),
    ),
    free(&[Effect::scry(1), Effect::surveil(1)], None),
    free(
        &[Effect::DiscardHand {
            who: PlayerRel::You,
        }],
        None,
    ),
    free(
        &[Effect::DiscardHand {
            who: PlayerRel::EachOpponent,
        }],
        None,
    ),
];

fn cards() -> Vec<&'static CardDef> {
    let plain = |index, face, abilities| card(index, face, KeywordSet::EMPTY, abilities);
    let enchantment = |name| face(name, "{0}", TypeSet::ENCHANTMENT);
    vec![
        plain(BEAR, creature_face("Bear", "{0}", 2, 2), &[]),
        plain(LEAVER, creature_face("Leaver", "{0}", 2, 2), LEAVES),
        plain(HANDS, enchantment("Hands"), TO_HAND),
        plain(DRIVER, face("Driver", "{0}", TypeSet::ARTIFACT), DRIVE),
        plain(TAPS, enchantment("Taps"), TOGETHER),
        plain(LOOKS, enchantment("Looks"), LOOKING),
        plain(ONCE, enchantment("Once"), ONLY_ONCE),
        plain(KEEPSAKE, face("Keepsake", "{0}", TypeSet::SORCERY), KEPT),
        plain(COUNTS, enchantment("Counts"), COUNTING),
        plain(AGAIN, enchantment("Again"), ONCE_MORE),
        plain(DEVOTION, enchantment("Devotion"), DEVOTED),
        plain(SPARK, face("Spark", "{0}", TypeSet::INSTANT), SPARKING),
        plain(PUPIL, creature_face("Pupil", "{0}", 1, 1), STUDIES),
        plain(HIGHBORN, creature_face("Highborn", "{0}", 1, 1), RICHEST),
        plain(LESSON, face("Lesson", "{0}", TypeSet::INSTANT), SPARKING),
    ]
}

fn board<const N: usize>(seed: u64, seats: [Seat; N]) -> Bench {
    let mut engine = bench(seed, cards(), seats);
    to_main(&mut engine, me());
    engine
}

/// Resolves everything; what is arranged stays in the order offered, so what
/// is looked at in a library stays on top.
pub(super) fn finish(engine: &mut Bench) {
    for _ in 0..200 {
        match engine.pending().clone() {
            Pending::Priority { player, .. }
                if player == me() && engine.state().zones.stack_is_empty() =>
            {
                return;
            }
            Pending::Arrange {
                player,
                cards,
                piles,
                ..
            } => {
                let piles = crate::choice::default_arrangement(&cards, &piles)
                    .expect("a legal arrangement");
                engine
                    .apply(player, PlayerAction::Arrange { piles })
                    .expect("the cards stay where they are");
            }
            pending => assert!(walk_past(engine, &pending), "unexpected {pending:?}"),
        }
    }
    panic!("never settled");
}

/// One of the Driver's abilities; the life its controller gained by it.
fn act(engine: &mut Bench, ability: u32, target: Option<ObjectId>) -> i32 {
    let before = life(engine, me());
    let driver = the(engine, ZoneLocation::Battlefield, DRIVER);
    activate(engine, me(), driver, ability);
    if let Some(target) = target {
        engine
            .apply(
                me(),
                PlayerAction::ChooseTargets {
                    objects: vec![target],
                    players: vec![],
                },
            )
            .expect("a legal target");
    }
    finish(engine);
    life(engine, me()) - before
}

/// A creature that leaves for the hand or exile left "without dying"; one
/// that dies did not (CR 700.4).
#[test]
fn leaving_without_dying_is_every_way_but_the_graveyard() {
    for (how, expected) in [
        // The Leaver and the Bear, each seen by both watchers.
        (BOUNCE_ALL, 2 + 20),
        (EXILE_ALL, 2),
        (WRATH, 0),
    ] {
        let mut engine = board(
            760,
            [
                Seat::with(&[LEAVER, HANDS, DRIVER, BEAR]),
                Seat::with(&[BEAR]),
            ],
        );
        assert_eq!(act(&mut engine, how, None), expected, "{how}");
    }
}

/// CR 603.10a: who controlled it is asked as it last was on the battlefield,
/// and a token returned to a hand was returned to it (CR 111.7).
#[test]
fn it_looks_back_at_who_controlled_the_permanent() {
    let mut engine = board(761, [Seat::with(&[HANDS, DRIVER]), Seat::with(&[BEAR])]);
    assert_eq!(act(&mut engine, BOUNCE_ALL, None), 0, "not yours");
    let mut engine = board(762, [Seat::with(&[HANDS, DRIVER]), Seat::with(&[BEAR])]);
    let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
    act(&mut engine, STEAL, Some(bear));
    assert_eq!(act(&mut engine, BOUNCE_ALL, None), 10, "yours when it left");
    act(&mut engine, SOLDIERS, None);
    assert_eq!(act(&mut engine, BOUNCE_ALL, None), 20, "two tokens");
}

fn attack(engine: &mut Bench, with: &[ObjectId]) {
    walk_until(
        engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == me()),
    );
    let attackers = with
        .iter()
        .map(|&id| (id, Defender::Player(them())))
        .collect();
    engine
        .apply(me(), PlayerAction::DeclareAttackers { attackers })
        .expect("a legal attack");
}

/// CR 603.2c and 603.2e: one trigger for permanents that become tapped at one
/// time, none for one that was tapped already or that is somebody else's.
#[test]
fn permanents_tapped_together_are_one_event() {
    let set_up = |seed| {
        board(
            seed,
            [
                Seat::with(&[TAPS, DRIVER, BEAR, BEAR, BEAR]),
                Seat::with(&[BEAR]),
            ],
        )
    };
    let mut engine = set_up(763);
    let bears = objects(&engine, ZoneLocation::Battlefield, BEAR);
    let (mine, theirs): (Vec<_>, Vec<_>) = bears.into_iter().partition(|&id| {
        engine
            .state()
            .object(id)
            .is_some_and(|o| o.controller == me())
    });
    let before = life(&engine, me());
    attack(&mut engine, &mine);
    finish(&mut engine);
    assert_eq!(life(&engine, me()) - before, 1, "one declaration of three");

    let mut engine = set_up(764);
    assert_eq!(act(&mut engine, TAP_ONE, Some(theirs[0])), 0, "not yours");
    assert_eq!(act(&mut engine, TAP_ONE, Some(mine[0])), 1);
    assert_eq!(
        act(&mut engine, TAP_ONE, Some(mine[0])),
        0,
        "tapped already"
    );
    assert_eq!(act(&mut engine, TAP_ALL, None), 1, "the other two at once");
    assert_eq!(act(&mut engine, TAP_ALL, None), 0);
}

/// "Whenever you scry or surveil, …. This ability triggers only once each
/// turn": one limit for both events, and without it a trigger for each.
#[test]
fn two_events_share_the_limit_of_one_ability() {
    let mut engine = board(765, [Seat::with(&[LOOKS, DRIVER]), Seat::default()]);
    assert_eq!(act(&mut engine, SCRY_AND_SURVEIL, None), 1 + 20);
    assert_eq!(act(&mut engine, SCRY_AND_SURVEIL, None), 20);
    to_main(&mut engine, them());
    to_main(&mut engine, me());
    assert_eq!(
        act(&mut engine, SCRY_AND_SURVEIL, None),
        1 + 20,
        "next turn"
    );
}

/// "This ability triggers only once": for two events at one time, for the
/// next turn, and until the permanent is a new object (CR 400.7).
#[test]
fn an_ability_that_triggers_only_once_never_triggers_again() {
    let mut engine = board(766, [Seat::with(&[ONCE, DRIVER]), Seat::default()]);
    assert_eq!(act(&mut engine, SOLDIERS, None), 1);
    assert_eq!(act(&mut engine, SOLDIERS, None), 0);
    to_main(&mut engine, them());
    to_main(&mut engine, me());
    assert_eq!(act(&mut engine, SOLDIERS, None), 0, "nor in a later turn");
    let once = the(&engine, ZoneLocation::Battlefield, ONCE);
    let state = engine.dev_state_mut(me()).expect("dev commands");
    for zone in [ZoneLocation::Exile(me()), ZoneLocation::Battlefield] {
        state
            .move_object(once, zone, ZonePosition::Top, Cause::DevCommand)
            .expect("the blink");
    }
    assert_eq!(act(&mut engine, SOLDIERS, None), 1, "a new object");
}

/// "When you discard this card" asks for no cause, and only for this card.
#[test]
fn a_card_you_discard_is_heard_whoever_made_you() {
    for (who, ability, expected) in [(me(), DISCARD, 3), (them(), RIVALS_DISCARD, 0)] {
        let hand = |seat: PlayerId| {
            if seat == who {
                Seat::default().holding(&[KEEPSAKE, SPARK])
            } else {
                Seat::default().holding(&[SPARK])
            }
        };
        let mut mine = hand(me());
        mine.battlefield = vec![DRIVER];
        let mut engine = board(767, [mine, hand(them())]);
        let before = life(&engine, them());
        assert_eq!(act(&mut engine, ability, None), expected);
        let theirs = life(&engine, them()) - before;
        assert_eq!(theirs, 3 - expected, "the player who discarded it gains");
    }
}

/// The second noncreature spell, not the second spell, and not the third.
#[test]
fn only_the_spells_that_match_are_counted() {
    let mut engine = board(
        768,
        [
            Seat::with(&[COUNTS]).holding(&[SPARK, BEAR, SPARK, SPARK]),
            Seat::default(),
        ],
    );
    let gained = [SPARK, BEAR, SPARK, SPARK].map(|index| {
        let before = life(&engine, me());
        let spell = objects(&engine, ZoneLocation::Hand(me()), index)[0];
        engine
            .apply(me(), PlayerAction::CastSpell { card: spell })
            .expect("a free spell");
        finish(&mut engine);
        life(&engine, me()) - before
    });
    assert_eq!(gained, [0, 0, 1, 0]);
}

/// "If this creature isn't prepared" (CR 723.3a): the second upkeep finds it
/// prepared.
#[test]
fn a_prepared_creature_does_not_prepare_again() {
    let mut engine = board(769, [Seat::with(&[PUPIL]), Seat::default()]);
    let mut gained = vec![];
    for _ in 0..2 {
        to_main(&mut engine, them());
        let before = life(&engine, me());
        to_main(&mut engine, me());
        gained.push(life(&engine, me()) - before);
    }
    assert_eq!(gained[1], 0, "prepared by then");
    let pupil = the(&engine, ZoneLocation::Battlefield, PUPIL);
    assert!(
        engine
            .state()
            .object(pupil)
            .is_some_and(|o| o.riders.contains(&crate::object::Rider::Prepared))
    );
}

/// "While you have the most life or are tied for most life".
#[test]
fn the_most_life_is_asked_of_every_player() {
    for (theirs, expected) in [(19, 1), (20, 1), (21, 0)] {
        let mut engine = board(770, [Seat::with(&[HIGHBORN]), Seat::default().at(theirs)]);
        let highborn = the(&engine, ZoneLocation::Battlefield, HIGHBORN);
        let before = life(&engine, me());
        attack(&mut engine, &[highborn]);
        finish(&mut engine);
        assert_eq!(life(&engine, me()) - before, expected, "{theirs}");
    }
}

/// An ability that triggers only once, this turn or ever, does so where another
/// permanent says it triggers an additional time: how often it may trigger is
/// its own to say. The unlimited ability beside it does trigger again
/// (CR 603.2d).
#[test]
fn a_limited_trigger_is_not_doubled() {
    let mut engine = bench_now(
        770,
        cards(),
        [Seat::with(&[LOOKS, ONCE, DRIVER, AGAIN]), Seat::default()],
    );
    to_main(&mut engine, me());
    assert_eq!(
        act(&mut engine, SCRY_AND_SURVEIL, None),
        1 + 4 * 10,
        "two events, once and four times"
    );
    assert_eq!(act(&mut engine, SOLDIERS, None), 1, "one of two creatures");
    assert_eq!(act(&mut engine, SOLDIERS, None), 0);
    to_main(&mut engine, them());
    to_main(&mut engine, me());
    assert_eq!(act(&mut engine, SCRY_AND_SURVEIL, None), 41, "a new turn");
    assert_eq!(act(&mut engine, SOLDIERS, None), 0, "only once at all");
}

/// A token returned to a hand is no more by the time the ability resolves
/// (CR 111.7): the player whose token it was discards.
#[test]
fn the_owner_of_a_token_that_left_is_known() {
    let revision = baylee_core::preset::RULES_REVISION;
    for (revision, discarded) in [(5, 0), (revision, 2)] {
        let mut engine = bench_at(
            revision,
            771,
            cards(),
            [
                Seat::with(&[DRIVER]).holding(&[SPARK, KEEPSAKE, LESSON]),
                Seat::with(&[DEVOTION]).holding(&[SPARK, SPARK]),
            ],
        );
        to_main(&mut engine, me());
        let hand = |engine: &Bench, seat| engine.state().zones.list(ZoneLocation::Hand(seat)).len();
        act(&mut engine, SOLDIERS, None);
        let before = [me(), them()].map(|seat| hand(&engine, seat));
        activate_driver(&mut engine, BOUNCE_ALL);
        for _ in 0..60 {
            match engine.pending().clone() {
                Pending::Priority { player, .. }
                    if player == me() && engine.state().zones.stack_is_empty() =>
                {
                    break;
                }
                Pending::ChooseCards {
                    player,
                    options,
                    min,
                    ..
                } => {
                    assert_eq!((player, min), (me(), 1), "their own card");
                    engine
                        .apply(
                            player,
                            PlayerAction::ChooseObjects {
                                objects: options[..1].to_vec(),
                            },
                        )
                        .expect("a discard");
                }
                pending => assert!(walk_past(&mut engine, &pending), "unexpected {pending:?}"),
            }
        }
        assert_eq!(
            [me(), them()].map(|seat| hand(&engine, seat)),
            [before[0] - discarded, before[1]],
            "revision {revision}"
        );
    }
}

fn activate_driver(engine: &mut Bench, ability: u32) {
    let driver = the(engine, ZoneLocation::Battlefield, DRIVER);
    activate(engine, me(), driver, ability);
}
