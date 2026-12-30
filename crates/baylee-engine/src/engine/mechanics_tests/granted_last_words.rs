//! An ability that was granted looks back like a printed one: what triggers as a
//! permanent leaves asks what it had right before (CR 603.10a), and not what is
//! still in force once it is gone.

use super::*;
use baylee_cards_dsl::{
    Amount, Condition, CopyCleanup, CounterKind, DamagedByScope, Duration, FaceDownSpec, Filter,
    GraveyardExileRider, Modifier, PlayerRel, RemoveCounterCount, RemoveCounterSubject,
    ReplacementRule, StateSubject, StateTransition, StaticRule, TargetSlot, TargetSpec, TokenDef,
    Trigger, ZoneRef, cost, static_ability, triggered,
};
use baylee_core::generated::subtypes::{artifact::EQUIPMENT, creature::CLERIC, enchantment::AURA};
use baylee_core::preset::RULES_REVISION;

mod departures;

const BEAR: u32 = 99_840;
const GIVER: u32 = 99_841;
const HAND: u32 = 99_842;
const RELIC: u32 = 99_843;
const PRIEST: u32 = 99_844;
const LORD: u32 = 99_845;
const STAFF: u32 = 99_846;
const WEAVER: u32 = 99_847;
const DOOMED: u32 = 99_848;
const CHAPEL: u32 = 99_849;
const MARSHAL: u32 = 99_850;
const USHER: u32 = 99_851;
const MIMIC: u32 = 99_852;
const HEIR: u32 = 99_853;
const SHROUD: u32 = 99_854;
const MARTYR: u32 = 99_855;
const TRAITOR: u32 = 99_856;

const CREATURE: TargetSpec = TargetSpec::Object(&Filter::CREATURE);
const TARGET: Option<TargetReq> = Some(TargetReq::one(CREATURE));
const LIFE: &[Effect] = &[Effect::GainLife {
    amount: Amount::Fixed(1),
}];

/// "When this creature dies, you gain 1 life."
static LAST_WORDS: AbilityDef = triggered!(Trigger::Dies(&Filter::This), LIFE);
/// "When this creature leaves the battlefield, you gain 1 life."
static PARTING: AbilityDef = triggered!(Trigger::LeavesBattlefield(&Filter::This), LIFE);
/// "Whenever another creature dies, you gain 1 life."
static MOURNING: AbilityDef = triggered!(Trigger::Dies(&Filter::ANOTHER_CREATURE), LIFE);

static SPIRIT: TokenDef = TokenDef {
    name: "Spirit",
    types: TypeSet::CREATURE,
    power: Some(1),
    toughness: Some(1),
    ..TokenDef::DEFAULT
};

/// "Target creature gains …", with no end to it or with one.
const fn gives(ability: &'static AbilityDef, duration: Duration) -> Effect {
    Effect::continuous(
        &Filter::This,
        Modifier::GrantTriggeredDefinition(ability),
        duration,
    )
}

const AGAIN_RULE: Modifier = Modifier::Rule(StaticRule::TriggersAgain);

const fn says(modifier: Modifier, duration: Duration) -> Effect {
    Effect::continuous(&Filter::This, modifier, duration)
}

const DIES: u32 = 0;
const LEAVES: u32 = 1;
const MOURNS: u32 = 2;
const DIES_THIS_TURN: u32 = 3;
const DIES_PERPETUALLY: u32 = 4;
const AGAIN: u32 = 5;
const AGAIN_PERPETUALLY: u32 = 6;
const DIES_WITH_COUNTER: u32 = 7;
const FORGETS: u32 = 8;
const CONVERTS: u32 = 9;
const REVIVES: u32 = 10;
const DIES_WITH_GIVER: u32 = 11;
const AGAIN_WITH_COUNTER: u32 = 12;
const COMES_OVER: u32 = 13;
static GIVEN: &[AbilityDef] = &[
    free(&[gives(&LAST_WORDS, Duration::Indefinitely)], TARGET),
    free(&[gives(&PARTING, Duration::Indefinitely)], TARGET),
    free(&[gives(&MOURNING, Duration::Indefinitely)], TARGET),
    free(&[gives(&LAST_WORDS, Duration::UntilEndOfTurn)], TARGET),
    free(&[gives(&LAST_WORDS, Duration::Perpetual)], TARGET),
    free(&[says(AGAIN_RULE, Duration::Indefinitely)], TARGET),
    free(&[says(AGAIN_RULE, Duration::Perpetual)], TARGET),
    free(
        &with_counter(Modifier::GrantTriggeredDefinition(&LAST_WORDS)),
        TARGET,
    ),
    free(
        &[says(Modifier::LoseAllAbilities, Duration::Indefinitely)],
        TARGET,
    ),
    free(
        &[says(Modifier::AddSubtype(CLERIC), Duration::Indefinitely)],
        TARGET,
    ),
    free(
        &[says(
            Modifier::AddKeyword(KeywordSet::UNDYING),
            Duration::Indefinitely,
        )],
        TARGET,
    ),
    free(
        &[gives(&LAST_WORDS, Duration::WhileSourceOnBattlefield)],
        TARGET,
    ),
    free(&with_counter(AGAIN_RULE), TARGET),
    free(
        &[says(Modifier::GainControl, Duration::Indefinitely)],
        TARGET,
    ),
];
/// "Put a +1/+1 counter on target creature. For as long as it is there, …"
const fn with_counter(modifier: Modifier) -> [Effect; 2] {
    [
        Effect::AddCounter {
            kind: CounterKind::P1P1,
            amount: Amount::Fixed(1),
        },
        Effect::ModifyTargets {
            modifier,
            duration: Duration::WhileCounterRemains(CounterKind::P1P1),
        },
    ]
}

const DESTROY: u32 = 0;
const DESTROY_ALL: u32 = 1;
const RETURN: u32 = 2;
const EXILE: u32 = 3;
const BLINK: u32 = 4;
const TOKEN: u32 = 5;
const DESTROY_EVERYTHING: u32 = 6;
const COPY: u32 = 7;
const EXILE_THEN_DESTROY_ALL: u32 = 8;
const PING: u32 = 9;
const SACRIFICE: u32 = 10;
const UNCOUNT_THEN_DESTROY: u32 = 11;
const DESTROY_THEN_ALL: u32 = 12;
const SILENCE_THEN_DESTROY_ALL: u32 = 13;
const DESTROY_THEN_SILENCE: u32 = 14;
const TAKE_THEN_DESTROY_ALL: u32 = 15;
const PHASE_THEN_DESTROY_ALL: u32 = 16;
const HURT_THEN_DESTROY: u32 = 17;
const TURN_DOWN: u32 = 18;
const PHASE_OUT: u32 = 19;
const SILENCE: Effect = says(Modifier::LoseAllAbilities, Duration::Indefinitely);
const DESTROY_CREATURES: Effect = Effect::destroy_all(&Filter::CREATURE);
const ANY: TargetSpec = TargetSpec::Object(&Filter::Any);
const AWAY: Effect = Effect::PhaseOut { target: Some(ANY) };
static DEEDS: &[AbilityDef] = &[
    free(&[Effect::destroy(CREATURE)], TARGET),
    free(&[Effect::destroy_all(&Filter::CREATURE)], None),
    free(&[Effect::bounce(CREATURE)], TARGET),
    free(&[Effect::Exile { target: CREATURE }], TARGET),
    free(
        &[Effect::Blink {
            target: CREATURE,
            owner_control: true,
        }],
        TARGET,
    ),
    free(&[Effect::CreateToken { token: &SPIRIT }], None),
    free(&[Effect::destroy_all(&Filter::Any)], None),
    free(
        &[Effect::CreateTokenCopy {
            target: CREATURE,
            controller: PlayerRel::You,
            amount: Amount::Fixed(1),
            mods: &[],
            tapped: false,
            attacking: false,
            haste_until_eot: false,
            cleanup: CopyCleanup::None,
        }],
        TARGET,
    ),
    free(
        &[
            Effect::Exile { target: CREATURE },
            Effect::destroy_all(&Filter::CREATURE),
        ],
        TARGET,
    ),
    free(
        &[Effect::DealDamage {
            amount: Amount::Fixed(1),
            target: CREATURE,
        }],
        TARGET,
    ),
    paid(
        cost!(TapSelf, Sacrifice(&CLERICS)),
        &[Effect::Scry {
            amount: Amount::Fixed(0),
        }],
        None,
    ),
    free(
        &[
            Effect::RemoveCounters {
                subject: RemoveCounterSubject::Targets,
                kind: None,
                count: RemoveCounterCount::Exact(Amount::Fixed(1)),
            },
            Effect::destroy(CREATURE),
        ],
        TARGET,
    ),
    free(
        &[Effect::destroy(ANY), DESTROY_CREATURES],
        Some(TargetReq::one(ANY)),
    ),
    free(&[SILENCE, DESTROY_CREATURES], Some(TargetReq::one(ANY))),
    free(
        &[Effect::destroy_all(&BEARS), SILENCE],
        Some(TargetReq::one(ANY)),
    ),
    free(
        &[
            says(Modifier::GainControl, Duration::Indefinitely),
            DESTROY_CREATURES,
        ],
        TARGET,
    ),
    free(&[AWAY, DESTROY_CREATURES], TARGET),
    free(
        &[
            Effect::LoseLife {
                amount: Amount::Fixed(1),
                target: PlayerRel::EachPlayer,
            },
            Effect::destroy(CREATURE),
        ],
        TARGET,
    ),
    free(
        &[Effect::SetState {
            subject: StateSubject::Targets,
            transition: StateTransition::TurnFaceDown(FaceDownSpec::DEFAULT),
            if_cant: &[],
        }],
        TARGET,
    ),
    free(&[AWAY], TARGET),
];

static BEARS: Filter = Filter::Named("Bear");

static CLERICS: Filter = Filter::And(&[Filter::HasSubtype(CLERIC), Filter::ControlledByYou]);
/// "As long as you control a Cleric, this artifact has "Whenever another
/// creature dies, you gain 1 life.""
static RELICS: &[AbilityDef] = &[static_ability!(
    Filter::This,
    Modifier::GrantTriggeredDefinition(&MOURNING),
    condition = Some(Condition::ControlCount(&CLERICS, 1))
)];
/// "Creatures you control have "Whenever another creature dies, you gain 1
/// life.""
static LORDLY: &[AbilityDef] = &[static_ability!(
    Filter::YOUR_CREATURE,
    Modifier::GrantTriggeredDefinition(&MOURNING)
)];
/// "Equipped creature has "When this creature leaves the battlefield, you gain
/// 1 life."" Equip {0}
static WORN: &[AbilityDef] = &[
    baylee_cards_dsl::equip!(cost!("{0}")),
    static_ability!(
        Filter::And(&[Filter::CREATURE, Filter::AttachedToBySource]),
        Modifier::GrantTriggeredDefinition(&PARTING)
    ),
];
/// "Enchant creature. Enchanted creature has "When this creature leaves the
/// battlefield, you gain 1 life.""
static LAID_ON: &[AbilityDef] = &[
    baylee_cards_dsl::spell!(&[Effect::AttachSelf { target: CREATURE }], targets = TARGET),
    static_ability!(
        Filter::And(&[Filter::CREATURE, Filter::AttachedToBySource]),
        Modifier::GrantTriggeredDefinition(&PARTING)
    ),
];
/// "As long as this is paired with another creature, each of those creatures has
/// "When this creature dies, you gain 1 life.""
static WOVEN: &[AbilityDef] = &[static_ability!(
    Filter::SOULBOND_PAIR,
    Modifier::GrantTriggeredDefinition(&LAST_WORDS),
    condition = Some(Condition::IsPaired)
)];

/// "Whenever a Cleric you control dies, you gain 1 life."
static PIOUS: &[AbilityDef] = &[triggered!(Trigger::Dies(&CLERICS), LIFE)];
/// "Each creature you control with a +1/+1 counter on it has "When this creature
/// dies, you gain 1 life.""
static COUNTED: &[AbilityDef] = &[static_ability!(
    Filter::And(&[
        Filter::CREATURE,
        Filter::ControlledByYou,
        Filter::HasCounter(CounterKind::P1P1)
    ]),
    Modifier::GrantTriggeredDefinition(&LAST_WORDS)
)];
/// "Creatures you control have "When this creature leaves the battlefield, you
/// gain 1 life.""
static USHERED: &[AbilityDef] = &[static_ability!(
    Filter::YOUR_CREATURE,
    Modifier::GrantTriggeredDefinition(&PARTING)
)];

/// "{0}: This creature becomes a copy of target creature", for good or until end
/// of turn.
static MIMICS: &[AbilityDef] = &[
    free(&[a_copy(false)], TARGET),
    free(&[a_copy(true)], TARGET),
];
const fn a_copy(until_eot: bool) -> Effect {
    Effect::BecomeCopy {
        subject: TargetSlot::This,
        subject_filter: None,
        original: CREATURE,
        original_is_second_target: false,
        until_eot,
        mods: &[],
    }
}
/// "Remove a +1/+1 counter from this creature, Sacrifice this creature: Scry 0."
static MARTYRED: &[AbilityDef] = &[paid(
    cost!(
        RemoveCounterSelf {
            kind: CounterKind::P1P1,
            n: 1
        },
        SacrificeSelf
    ),
    &[Effect::Scry {
        amount: Amount::Fixed(0),
    }],
    None,
)];
/// "If an Usher or a Cleric an opponent controls would die, exile it instead and
/// create a Spirit."
static TURNS: &[AbilityDef] = &[AbilityDef::Replacement(
    ReplacementRule::ExileInsteadOfGraveyardWithRider {
        filter: &Filter::Or(&[Filter::Named("Usher"), Filter::HasSubtype(CLERIC)]),
        origin: Some(ZoneRef::Battlefield),
        owner: None,
        controller_lki: Some(PlayerRel::Opponent),
        damaged_by: DamagedByScope::Any,
        link_to_source: false,
        rider: GraveyardExileRider::CreateToken {
            token: &SPIRIT,
            count: 1,
        },
    },
)];
/// "Whenever a creature dies, create a token that's a copy of it."
static INHERITS: &[AbilityDef] = &[triggered!(
    Trigger::Dies(&Filter::CREATURE),
    &[Effect::CreateTokenCopyOfDeparted {
        amount: Amount::Fixed(1),
        mods: &[],
    }]
)];

fn board(revision: u16, mine: &[u32]) -> Bench {
    board_against(revision, mine, &[])
}

fn board_against(revision: u16, mine: &[u32], theirs: &[u32]) -> Bench {
    board_with(revision, mine, theirs, &[])
}

fn board_with(revision: u16, mine: &[u32], theirs: &[u32], extra: &'static [AbilityDef]) -> Bench {
    let creature = |index, name, abilities| {
        let face = creature_face(name, "{0}", 1, 1);
        card(index, face, KeywordSet::EMPTY, abilities)
    };
    let artifact = |index, name, subtypes, abilities| {
        let face = FaceDef {
            subtypes,
            ..face(name, "{0}", TypeSet::ARTIFACT)
        };
        card(index, face, KeywordSet::EMPTY, abilities)
    };
    let priest = FaceDef {
        subtypes: &[CLERIC],
        ..creature_face("Priest", "{0}", 1, 1)
    };
    let shroud = FaceDef {
        subtypes: &[AURA],
        ..face("Shroud", "{0}", TypeSet::ENCHANTMENT)
    };
    let mut cards = vec![
        creature(BEAR, "Bear", &[]),
        creature(WEAVER, "Weaver", WOVEN),
        creature(LORD, "Lord", LORDLY),
        creature(DOOMED, "Doomed", core::slice::from_ref(&LAST_WORDS)),
        creature(USHER, "Usher", USHERED),
        creature(MARTYR, "Martyr", MARTYRED),
        card(PRIEST, priest, KeywordSet::EMPTY, &[]),
        // Two that no "destroy all creatures" reaches.
        artifact(GIVER, "Giver", &[], GIVEN),
        artifact(HAND, "Hand", &[], DEEDS),
        artifact(RELIC, "Relic", &[], RELICS),
        card(
            MIMIC,
            creature_face("Mimic", "{0}", 3, 3),
            KeywordSet::EMPTY,
            MIMICS,
        ),
        artifact(HEIR, "Heir", &[], INHERITS),
        artifact(TRAITOR, "Traitor", &[], TURNS),
        artifact(CHAPEL, "Chapel", &[], PIOUS),
        artifact(MARSHAL, "Marshal", &[], COUNTED),
        artifact(STAFF, "Staff", &[EQUIPMENT], WORN),
        card(SHROUD, shroud, KeywordSet::EMPTY, LAID_ON),
    ];
    let mut board = vec![GIVER, HAND];
    if !extra.is_empty() {
        cards.push(artifact(departures::TOOL, "Tool", &[], extra));
        board.push(departures::TOOL);
    }
    board.extend(mine);
    let seats = [Seat::with(&board).holding(&[SHROUD]), Seat::with(theirs)];
    let mut engine = bench_at(revision, 840, cards, seats);
    to_main(&mut engine, me());
    engine
}

/// Uses ability `which` of `of` on `target` and lets everything resolve.
fn does(engine: &mut Bench, of: u32, which: u32, target: Option<ObjectId>) {
    let source = the(engine, ZoneLocation::Battlefield, of);
    activate(engine, me(), source, which);
    if let Some(target) = target {
        let objects = vec![target];
        let aim = PlayerAction::ChooseTargets {
            objects,
            players: vec![],
        };
        engine.apply(me(), aim).expect("a target");
    }
    // The one that is sacrificed to it.
    if let Pending::ChooseCards { options, .. } = engine.pending() {
        let objects = options.clone();
        assert_eq!(objects.len(), 1);
        let chosen = PlayerAction::ChooseObjects { objects };
        engine.apply(me(), chosen).expect("the cost");
    }
    settle(engine, me());
}

/// [`does`] for each of `deeds` in turn on `target`.
fn suffers(engine: &mut Bench, target: ObjectId, deeds: &[(u32, u32)]) {
    for &(of, which) in deeds {
        does(engine, of, which, Some(target));
    }
}

/// The token its controller has.
fn the_token(engine: &Bench) -> ObjectId {
    let mut there = engine.state().battlefield_seen();
    there
        .find(|&id| {
            let object = engine.state().object(id).expect("on the battlefield");
            object.card.is_none()
        })
        .expect("a token")
}

fn on_board(engine: &Bench, card: u32) -> ObjectId {
    the(engine, ZoneLocation::Battlefield, card)
}

fn gained(engine: &Bench) -> i32 {
    life(engine, me()) - 20
}

/// What is gained at the current revision and at the one before the fix.
fn now_and_before(mine: &[u32], play: impl Fn(&mut Bench)) -> (i32, i32) {
    let at = |revision| {
        let mut engine = board(revision, mine);
        play(&mut engine);
        gained(&engine)
    };
    (at(RULES_REVISION), at(7))
}

/// Given for good, for the turn or perpetually: the creature had it as it died.
#[test]
fn what_a_creature_was_given_for_good_triggers_at_its_death() {
    let dies = |given| {
        now_and_before(&[BEAR], move |e| {
            let bear = on_board(e, BEAR);
            does(e, GIVER, given, Some(bear));
            does(e, HAND, DESTROY, Some(bear));
        })
    };
    assert_eq!(dies(DIES), (1, 0));
    assert_eq!(dies(LEAVES), (1, 0));
    assert_eq!(dies(DIES_PERPETUALLY), (1, 0));
    assert_eq!(dies(DIES_THIS_TURN), (1, 1));
}

/// Wherever it goes; and "dies" is not "leaves".
#[test]
fn it_triggers_on_the_way_to_a_hand_and_to_exile() {
    let goes = |given, deed| {
        now_and_before(&[BEAR], move |e| {
            let bear = on_board(e, BEAR);
            does(e, GIVER, given, Some(bear));
            does(e, HAND, deed, Some(bear));
        })
    };
    for deed in [RETURN, EXILE] {
        assert_eq!(goes(LEAVES, deed), (1, 0), "deed {deed}");
        assert_eq!(goes(DIES, deed), (0, 0), "deed {deed}");
    }
}

/// Back before anything asks, as a new object: the one that left had it, the one
/// that came back does not.
#[test]
fn it_triggers_for_a_creature_that_is_back_at_once() {
    let blinks = |times| {
        now_and_before(&[BEAR], move |e| {
            let bear = on_board(e, BEAR);
            does(e, GIVER, LEAVES, Some(bear));
            for _ in 0..times {
                does(e, HAND, BLINK, Some(bear));
            }
        })
    };
    assert_eq!(blinks(1), (1, 0));
    assert_eq!(blinks(2), (1, 0));
}

/// A token ceases to exist before its trigger is collected, and a copy has only
/// what its original prints (CR 707.2).
#[test]
fn it_triggers_for_a_token_and_not_for_a_copy() {
    let token = now_and_before(&[], |e| {
        does(e, HAND, TOKEN, None);
        let token = the_token(e);
        does(e, GIVER, DIES, Some(token));
        does(e, HAND, DESTROY, Some(token));
    });
    assert_eq!(token, (1, 0));
    let copy = now_and_before(&[BEAR], |e| {
        let bear = on_board(e, BEAR);
        does(e, GIVER, DIES, Some(bear));
        does(e, HAND, COPY, Some(bear));
        let copy = the_token(e);
        does(e, HAND, DESTROY, Some(copy));
    });
    assert_eq!(copy, (0, 0));
}

/// All at once: each sees the others die, whatever order they are moved in
/// (CR 603.10a).
#[test]
fn a_mass_death_is_seen_by_all_who_die_in_it() {
    let wipe = now_and_before(&[BEAR, PRIEST, LORD], |e| {
        for card in [BEAR, PRIEST, LORD] {
            let id = on_board(e, card);
            does(e, GIVER, DIES, Some(id));
        }
        does(e, HAND, DESTROY_ALL, None);
    });
    // Three last words, and each of the three sees two others die by the Lord.
    assert_eq!(wipe, (9, 6));
    let given = now_and_before(&[BEAR, PRIEST], |e| {
        let bear = on_board(e, BEAR);
        does(e, GIVER, MOURNS, Some(bear));
        does(e, HAND, DESTROY_ALL, None);
    });
    assert_eq!(given, (1, 0));
}

/// Whoever lives on had the ability too as the one that gave it left.
#[test]
fn who_survives_the_giver_sees_what_died_with_it() {
    let survives = now_and_before(&[BEAR, LORD], |e| {
        // The Bear is out of reach of what destroys the Lord.
        let lord = on_board(e, LORD);
        does(e, HAND, DESTROY, Some(lord));
    });
    assert_eq!(survives, (1, 0));
}

/// "As long as you control a Cleric, this has …", and the last Cleric dies.
#[test]
fn the_death_that_ends_the_condition_is_still_seen() {
    let relic = now_and_before(&[RELIC, PRIEST, BEAR], |e| {
        let priest = on_board(e, PRIEST);
        does(e, HAND, DESTROY, Some(priest));
    });
    assert_eq!(relic, (1, 0));
    // And the next one is not.
    let later = now_and_before(&[RELIC, PRIEST, BEAR], |e| {
        for card in [PRIEST, BEAR] {
            let id = on_board(e, card);
            does(e, HAND, DESTROY, Some(id));
        }
    });
    assert_eq!(later, (1, 0));
}

/// An Equipment that is destroyed with its creature, and one that stays.
#[test]
fn what_an_equipment_gave_is_there_as_both_leave() {
    let worn = |deed, on: bool| {
        now_and_before(&[BEAR, STAFF], move |e| {
            let bear = on_board(e, BEAR);
            does(e, STAFF, 0, Some(bear));
            does(e, HAND, deed, on.then_some(bear));
        })
    };
    assert_eq!(worn(DESTROY, true), (1, 1));
    assert_eq!(worn(DESTROY_EVERYTHING, false), (1, 1));
    assert_eq!(worn(RETURN, true), (1, 1));
    assert_eq!(worn(BLINK, true), (1, 1));
}

/// An Aura falls off after its creature is gone, or leaves together with it.
#[test]
fn what_an_aura_gave_is_there_as_its_creature_leaves() {
    let under = |deed, on: bool| {
        now_and_before(&[BEAR], move |e| {
            let bear = on_board(e, BEAR);
            let shroud = the(e, ZoneLocation::Hand(me()), SHROUD);
            let cast = PlayerAction::CastSpell { card: shroud };
            e.apply(me(), cast).expect("cast");
            let aim = PlayerAction::ChooseTargets {
                objects: vec![bear],
                players: vec![],
            };
            e.apply(me(), aim).expect("a target");
            settle(e, me());
            assert_eq!(on_board(e, SHROUD), shroud);
            does(e, HAND, deed, on.then_some(bear));
        })
    };
    assert_eq!(under(DESTROY, true), (1, 1));
    assert_eq!(under(DESTROY_EVERYTHING, false), (1, 1));
    assert_eq!(under(RETURN, true), (1, 1));
    assert_eq!(under(BLINK, true), (1, 1));
}

/// Either of a soulbond pair, and both at once.
#[test]
fn a_pair_is_a_pair_until_one_of_them_is_gone() {
    let pair = |dying: &'static [u32]| {
        now_and_before(&[BEAR, WEAVER], move |e| {
            let (bear, weaver) = (on_board(e, BEAR), on_board(e, WEAVER));
            assert!(e.state.pair_creatures(me(), weaver, None, bear, None));
            e.refresh_offer();
            match dying {
                [one] => {
                    let one = on_board(e, *one);
                    does(e, HAND, DESTROY, Some(one));
                }
                _ => does(e, HAND, DESTROY_ALL, None),
            }
        })
    };
    assert_eq!(pair(&[BEAR]), (1, 0), "the partner");
    assert_eq!(pair(&[WEAVER]), (1, 1), "the Weaver");
    assert_eq!(pair(&[BEAR, WEAVER]), (2, 1), "both");
}

/// However the last Cleric dies: by damage, with everything else, or as a cost,
/// whose triggers were always collected before a condition is asked again.
#[test]
fn a_condition_ends_with_the_death_and_not_before_it() {
    let ends = |deed, on: bool| {
        now_and_before(&[RELIC, PRIEST, BEAR], move |e| {
            let priest = on.then(|| on_board(e, PRIEST));
            does(e, HAND, deed, priest);
        })
    };
    assert_eq!(ends(PING, true), (1, 0));
    assert_eq!(ends(DESTROY_ALL, false), (2, 0));
    assert_eq!(ends(SACRIFICE, false), (1, 1));
}

/// The Cleric is exiled first and the Bear destroyed after it by one ability:
/// nothing had the ability any more as the Bear died, though the engine asked
/// only once both were gone.
#[test]
fn what_ended_earlier_in_the_same_resolution_does_not_look_back() {
    let relic = now_and_before(&[RELIC, PRIEST, BEAR], |e| {
        let priest = on_board(e, PRIEST);
        does(e, HAND, EXILE_THEN_DESTROY_ALL, Some(priest));
    });
    assert_eq!(relic, (0, 0));
    let counted = |deed| {
        now_and_before(&[BEAR], move |e| {
            let bear = on_board(e, BEAR);
            does(e, GIVER, DIES_WITH_COUNTER, Some(bear));
            does(e, HAND, deed, Some(bear));
        })
    };
    assert_eq!(counted(DESTROY), (1, 0));
    assert_eq!(counted(UNCOUNT_THEN_DESTROY), (0, 0));
}

/// The one that gives the ability leaves first, and the rest die after it by the
/// same ability: they had nothing any more, although all of it was collected in
/// one go and although the same instruction word moved both.
#[test]
fn who_dies_after_the_giver_has_nothing_of_it() {
    let after = |mine: &[u32], first: u32, deed| {
        now_and_before(mine, move |e| {
            let first = on_board(e, first);
            does(e, HAND, deed, Some(first));
        })
        .0
    };
    let lord = [LORD, PRIEST, BEAR];
    assert_eq!(after(&lord, LORD, EXILE_THEN_DESTROY_ALL), 0);
    // The Priest and the Bear see the Lord die, and not each other.
    assert_eq!(after(&lord, LORD, DESTROY_THEN_ALL), 2);
    let relic = [RELIC, PRIEST, BEAR];
    assert_eq!(after(&relic, PRIEST, DESTROY_THEN_ALL), 1);
    // For as long as its giver is there: destroyed with it, and after it.
    let borrowed = |deed, target: Option<u32>| {
        now_and_before(&[BEAR], move |e| {
            let bear = on_board(e, BEAR);
            does(e, GIVER, DIES_WITH_GIVER, Some(bear));
            let target = target.map(|card| on_board(e, card));
            does(e, HAND, deed, target);
        })
        .0
    };
    assert_eq!(borrowed(DESTROY_EVERYTHING, None), 1);
    assert_eq!(borrowed(DESTROY_THEN_ALL, Some(GIVER)), 0);
}

/// One instruction destroys them all, and between its first move and its second a
/// token enters: the board is brought up to date in the middle of an event. Who
/// leaves after that leaves together with who left before.
#[test]
fn a_token_that_enters_in_the_middle_of_a_mass_death_ends_nothing() {
    let theirs = |revision, board: &[u32]| {
        let mut engine = board_against(revision, &[TRAITOR], board);
        does(&mut engine, HAND, DESTROY_ALL, None);
        assert!(engine.state().object(the_token(&engine)).is_some());
        life(&engine, them()) - 20
    };
    // The Usher's own, the Bear's and the Priest's, whoever is moved first.
    for board in [[USHER, BEAR, PRIEST], [BEAR, PRIEST, USHER]] {
        assert_eq!(theirs(RULES_REVISION, &board), 3, "{board:?}");
        assert_eq!(theirs(7, &board), 3, "{board:?}");
    }
    // The last Cleric is exiled, and the Bear dies with it.
    for board in [[RELIC, PRIEST, BEAR], [RELIC, BEAR, PRIEST]] {
        assert_eq!(theirs(RULES_REVISION, &board), 1, "{board:?}");
        assert_eq!(theirs(7, &board), 0, "{board:?}");
    }
}

/// What ends with nothing in the journal to show for it, an ability that is lost
/// or a condition that changes hands, ends where it does: before what the same
/// ability does next, and after what it did first.
#[test]
fn what_ends_silently_ends_between_two_instructions() {
    let lord = |deed| {
        now_and_before(&[LORD, PRIEST, BEAR], move |e| {
            let lord = on_board(e, LORD);
            does(e, HAND, deed, Some(lord));
        })
        .0
    };
    assert_eq!(lord(SILENCE_THEN_DESTROY_ALL), 0);
    assert_eq!(lord(PHASE_THEN_DESTROY_ALL), 0);
    // Both the Priest and the Lord saw the Bear die before the Lord fell silent.
    assert_eq!(lord(DESTROY_THEN_SILENCE), 2);
    let relic = |deed| {
        let mut engine = board_against(RULES_REVISION, &[], &[RELIC, PRIEST, BEAR]);
        let priest = on_board(&engine, PRIEST);
        does(&mut engine, HAND, deed, Some(priest));
        life(&engine, them())
    };
    assert_eq!(relic(TAKE_THEN_DESTROY_ALL), 20);
    // A life lost first is not what ends the condition: the Priest's death is.
    assert_eq!(relic(HURT_THEN_DESTROY), 20);
}

/// The counter goes as the first part of a cost and the creature as the second:
/// the ability went with the counter.
#[test]
fn a_counter_paid_first_takes_its_ability_along() {
    let martyr = now_and_before(&[MARTYR], |e| {
        let martyr = on_board(e, MARTYR);
        does(e, GIVER, DIES_WITH_COUNTER, Some(martyr));
        does(e, MARTYR, 0, None);
        assert!(e.state().battlefield_seen().all(|id| id != martyr));
    });
    assert_eq!(martyr, (0, 0));
}

/// What was given for good stays through a change of control, a turn face down
/// and a phase out, and triggers for who controlled the creature last; and as a
/// sacrifice pays a cost.
#[test]
fn what_was_given_for_good_stays_with_the_creature() {
    let bear = |deeds: &'static [(u32, u32)]| {
        now_and_before(&[BEAR], move |e| {
            let bear = on_board(e, BEAR);
            suffers(e, bear, deeds);
        })
    };
    assert_eq!(
        bear(&[(GIVER, DIES), (HAND, TURN_DOWN), (HAND, DESTROY)]),
        (1, 0)
    );
    let paid = now_and_before(&[PRIEST], |e| {
        let priest = on_board(e, PRIEST);
        does(e, GIVER, DIES, Some(priest));
        does(e, HAND, SACRIFICE, None);
    });
    assert_eq!(paid, (1, 1));
    let phased = now_and_before(&[BEAR], |e| {
        let bear = on_board(e, BEAR);
        suffers(e, bear, &[(GIVER, DIES), (HAND, PHASE_OUT)]);
        walk_until(e, |e| e.state().turn.active == them());
        to_main(e, me());
        does(e, HAND, DESTROY, Some(bear));
    });
    assert_eq!(phased, (1, 0));
    for revision in [7, RULES_REVISION] {
        let mut engine = board_against(revision, &[], &[BEAR]);
        let bear = on_board(&engine, BEAR);
        let deeds = [(GIVER, DIES), (GIVER, COMES_OVER), (HAND, DESTROY)];
        suffers(&mut engine, bear, &deeds);
        let gain = i32::from(revision == RULES_REVISION);
        assert_eq!((gained(&engine), life(&engine, them())), (gain, 20));
    }
}

/// "Triggers an additional time", for as long as a counter remains: the death
/// after the counter is gone triggers once.
#[test]
fn a_death_does_not_trigger_again_by_what_has_ended() {
    let again = |deed| {
        now_and_before(&[DOOMED], move |e| {
            let doomed = on_board(e, DOOMED);
            does(e, GIVER, AGAIN_WITH_COUNTER, Some(doomed));
            does(e, HAND, deed, Some(doomed));
        })
    };
    assert_eq!(again(DESTROY), (2, 1));
    assert_eq!(again(UNCOUNT_THEN_DESTROY), (1, 1));
}

/// "Triggers an additional time", for good or perpetually, is said of the death
/// too.
#[test]
fn a_death_triggers_again_by_what_was_said_for_good() {
    let again = |given| {
        now_and_before(&[DOOMED], move |e| {
            let doomed = on_board(e, DOOMED);
            does(e, GIVER, given, Some(doomed));
            does(e, HAND, DESTROY, Some(doomed));
        })
    };
    assert_eq!(again(AGAIN), (2, 1));
    assert_eq!(again(AGAIN_PERPETUALLY), (2, 1));
}

/// What a creature is when it leaves has always been asked of its last state:
/// that it lost its abilities, what type it was given, its counters, undying.
#[test]
fn the_rest_of_its_last_state_is_read_as_before() {
    let dies = |mine: &[u32], given: &'static [u32]| {
        now_and_before(mine, move |e| {
            let bear = on_board(e, BEAR);
            for &one in given {
                does(e, GIVER, one, Some(bear));
            }
            does(e, HAND, DESTROY, Some(bear));
        })
    };
    assert_eq!(dies(&[BEAR], &[DIES, FORGETS]), (0, 0));
    assert_eq!(dies(&[BEAR, CHAPEL], &[CONVERTS]), (1, 1));
    assert_eq!(dies(&[BEAR, MARSHAL], &[]), (0, 0));
    // One by the counter and one by the Marshal.
    assert_eq!(dies(&[BEAR, MARSHAL], &[DIES_WITH_COUNTER]), (2, 1));
    for revision in [7, RULES_REVISION] {
        let mut engine = board(revision, &[BEAR]);
        let bear = on_board(&engine, BEAR);
        does(&mut engine, GIVER, REVIVES, Some(bear));
        does(&mut engine, HAND, DESTROY, Some(bear));
        let back = on_board(&engine, BEAR);
        let counters = &engine.state().object(back).expect("back").counters;
        assert_eq!(counters.get(CounterKind::P1P1), 1, "revision {revision}");
    }
}

/// A giver that is back at once gives the ability again; what left had it once.
#[test]
fn a_giver_that_is_back_at_once_does_not_give_it_twice() {
    let blinks = now_and_before(&[BEAR, USHER], |e| {
        let usher = on_board(e, USHER);
        does(e, HAND, BLINK, Some(usher));
        let bear = on_board(e, BEAR);
        does(e, HAND, BLINK, Some(bear));
    });
    assert_eq!(blinks, (2, 2));
}

/// A creature that dies as a copy is copied as what it was then (CR 707.2,
/// 608.2h), with the abilities it had by it.
#[test]
fn what_died_as_a_copy_is_copied_as_that_copy() {
    let left = |kind, revision| {
        let mut engine = board(revision, &[MIMIC, DOOMED, HEIR]);
        let e = &mut engine;
        let (mimic, doomed) = (on_board(e, MIMIC), on_board(e, DOOMED));
        does(e, MIMIC, kind, Some(doomed));
        does(e, HAND, DESTROY, Some(mimic));
        let own_words = gained(e);
        let token = the_token(e);
        let now = e.state().object(token).expect("the token");
        let name = e.state().names.get(now.characteristics().name).to_string();
        let power = now.characteristics().power;
        does(e, HAND, DESTROY, Some(token));
        (name, power, own_words, gained(e))
    };
    let doomed = || ("Doomed".to_string(), Some(1), 1, 2);
    let all = [0, 1].map(|kind| [7, RULES_REVISION].map(|revision| left(kind, revision)));
    assert_eq!(all, [[doomed(), doomed()], [doomed(), doomed()]]);
}
