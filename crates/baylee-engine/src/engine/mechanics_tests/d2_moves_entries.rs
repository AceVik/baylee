//! Tokens that enter blocking, cards that come back attached with another
//! face up, what was attached to a permanent that left, extra turns with rules
//! of their own and the top card of a graveyard named without a target
//! (`Effect::JoinBlock`, `ReturnSourceAttachedAs`, `CaptureAttachments`,
//! `ExtraTurnWith`, `TopOfGraveyard`), against made-up cards.
use super::*;
use baylee_cards_dsl::{
    Amount, AttachHost, DefinedObjects, Filter, Modifier, PlayerRel, TargetSpec, TokenDef, Trigger,
    triggered,
};
use baylee_core::generated::subtypes::enchantment::AURA;
use baylee_core::ids::Defender;

const BEAR: u32 = 99_501;
const AMBUSHER: u32 = 99_502;
const HERALD: u32 = 99_503;
const WARD: u32 = 99_504;
const COFFIN: u32 = 99_505;
const HOURGLASS: u32 = 99_506;
const DIGGER: u32 = 99_507;
const RELIC: u32 = 99_508;

static GUARD: TokenDef = TokenDef {
    name: "Guard",
    types: TypeSet::CREATURE,
    power: Some(0),
    toughness: Some(9),
    ..TokenDef::DEFAULT
};

static AMBUSH: &[AbilityDef] = &[free(
    &[
        Effect::CreateToken { token: &GUARD },
        Effect::JoinBlock {
            creatures: DefinedObjects::Found,
            attacker: TargetSpec::Object(&Filter::ATTACKING_CREATURE),
        },
    ],
    Some(TargetReq::one(TargetSpec::Object(
        &Filter::ATTACKING_CREATURE,
    ))),
)];

/// The attacker hears both sentences about being blocked.
static HERALDED: &[AbilityDef] = &[
    triggered!(Trigger::BecomesBlocked, &[Effect::gain_life(1)]),
    triggered!(
        Trigger::BecomesBlockedBy(&Filter::CREATURE),
        &[Effect::gain_life(10)]
    ),
    triggered!(
        Trigger::Blocks(&Filter::CREATURE),
        &[Effect::gain_life(100)]
    ),
];

/// An Aura that leaves with its creature and comes back as a Curse.
static WARDS: &[AbilityDef] = &[
    baylee_cards_dsl::spell!(
        &[Effect::AttachSelf {
            target: TargetSpec::Object(&Filter::CREATURE),
        }],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
    ),
    triggered!(
        Trigger::Dies(&Filter::AttachedToBySource),
        &[Effect::ReturnSourceAttachedAs {
            face: 1,
            host: TargetSpec::Player(PlayerRel::Opponent),
        }]
    ),
];
static CURSES: &[AbilityDef] = &[baylee_cards_dsl::spell!(
    &[Effect::AttachSelf {
        target: TargetSpec::AnyPlayer,
    }],
    targets = Some(TargetReq::one(TargetSpec::AnyPlayer))
)];
/// The same card with a back face no player can be enchanted by.
static MISMATCHED: &[AbilityDef] = &[baylee_cards_dsl::spell!(
    &[Effect::AttachSelf {
        target: TargetSpec::Object(&Filter::CREATURE),
    }],
    targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
)];

static COFFINS: &[AbilityDef] = &[triggered!(
    Trigger::Dies(&Filter::CREATURE),
    &[Effect::CaptureAttachments {
        of: TargetSpec::EventObject,
        filter: &Filter::HasSubtype(AURA),
        controlled_by: Some(PlayerRel::You),
        then: &[Effect::GainLife {
            amount: Amount::RememberedCount,
        }],
    }]
)];

static HOURS: &[AbilityDef] = &[
    free(
        &[Effect::ExtraTurnWith {
            during: &[Modifier::SkipUntapStep {
                who: PlayerRel::You,
            }],
            end_step: &[Effect::gain_life(5)],
        }],
        None,
    ),
    paid(Cost::TAP, &[Effect::gain_life(1)], None),
];

static DIGS: &[AbilityDef] = &[
    free(
        &[
            Effect::TopOfGraveyard {
                of: PlayerRel::Opponent,
                filter: &Filter::CREATURE,
                only_the_top: false,
            },
            Effect::reanimate(TargetSpec::Object(&Filter::Any)),
        ],
        None,
    ),
    free(
        &[
            Effect::TopOfGraveyard {
                of: PlayerRel::Opponent,
                filter: &Filter::CREATURE,
                only_the_top: true,
            },
            Effect::reanimate(TargetSpec::Object(&Filter::Any)),
        ],
        None,
    ),
];

fn aura(name: &'static str) -> FaceDef {
    FaceDef {
        subtypes: &[AURA],
        ..face(name, "{0}", TypeSet::ENCHANTMENT)
    }
}

fn two_faced(back: &'static [AbilityDef]) -> &'static CardDef {
    let faces: &'static [FaceDef] = Box::leak(Box::new([
        FaceDef {
            abilities: WARDS,
            ..aura("Ward")
        },
        FaceDef {
            abilities: back,
            castable_from_hand: false,
            mana_cost: ManaCost::ZERO,
            ..aura("Curse")
        },
    ]));
    Box::leak(Box::new(CardDef {
        faces,
        ..*card(WARD, aura("Ward"), KeywordSet::EMPTY, &[])
    }))
}

fn cards(back: &'static [AbilityDef]) -> Vec<&'static CardDef> {
    let plain = |index, face, abilities| card(index, face, KeywordSet::EMPTY, abilities);
    vec![
        plain(BEAR, creature_face("Bear", "{0}", 2, 2), &[]),
        plain(AMBUSHER, face("Ambusher", "{0}", TypeSet::ARTIFACT), AMBUSH),
        plain(HERALD, creature_face("Herald", "{0}", 2, 2), HERALDED),
        two_faced(back),
        plain(COFFIN, face("Coffin", "{0}", TypeSet::ARTIFACT), COFFINS),
        plain(
            HOURGLASS,
            face("Hourglass", "{0}", TypeSet::ARTIFACT),
            HOURS,
        ),
        plain(DIGGER, face("Digger", "{0}", TypeSet::ARTIFACT), DIGS),
        plain(RELIC, face("Relic", "{0}", TypeSet::ARTIFACT), &[]),
    ]
}

fn field(engine: &Bench, index: u32) -> ObjectId {
    the(engine, ZoneLocation::Battlefield, index)
}

fn guards(engine: &Bench) -> Vec<ObjectId> {
    let field = engine.state().zones.list(ZoneLocation::Battlefield);
    let token = |id: &ObjectId| engine.state().object(*id).is_some_and(|o| o.card.is_none());
    field.iter().copied().filter(token).collect()
}

#[track_caller]
fn attack_with(engine: &mut Bench, attackers: &[ObjectId]) {
    walk_until(engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    let attackers = attackers
        .iter()
        .map(|a| (*a, Defender::Player(them())))
        .collect();
    engine
        .apply(me(), PlayerAction::DeclareAttackers { attackers })
        .expect("the attack is legal");
}

/// The Ambusher's ability, aimed at `attacker` by its controller.
#[track_caller]
fn ambush(engine: &mut Bench, seat: PlayerId, attacker: ObjectId) {
    let source = field(engine, AMBUSHER);
    activate(engine, seat, source, 0);
    engine
        .apply(
            seat,
            PlayerAction::ChooseTargets {
                objects: vec![attacker],
                players: vec![],
            },
        )
        .expect("an attacking creature");
}

/// Put onto the battlefield blocking, the token blocks: the attacker is
/// blocked, "becomes blocked" and "becomes blocked by a creature" (CR 509.3c,
/// 509.3d), and nothing hears the token block (CR 509.3a). A second one is
/// another creature that blocks it, and it was blocked already.
#[test]
fn a_token_that_enters_blocking_blocks_and_never_blocked() {
    let mut engine = bench_now(
        501,
        cards(CURSES),
        [Seat::with(&[HERALD]), Seat::with(&[AMBUSHER])],
    );
    let herald = field(&engine, HERALD);
    let (mine, theirs) = (life(&engine, me()), life(&engine, them()));
    attack_with(&mut engine, &[herald]);
    let declared = |e: &Bench| {
        e.state().turn.step == crate::turn::Step::DeclareBlockers
            && e.state().zones.stack_is_empty()
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == them())
    };
    walk_until(&mut engine, declared);
    ambush(&mut engine, them(), herald);
    walk_until(&mut engine, |e| declared(e) && guards(e).len() == 1);
    assert_eq!(
        engine.state().combat.blockers_of(herald),
        guards(&engine),
        "it is blocking the creature the effect names"
    );
    assert_eq!(life(&engine, me()), mine + 11, "both sentences, once each");
    ambush(&mut engine, them(), herald);
    walk_until(&mut engine, |e| declared(e) && guards(e).len() == 2);
    assert_eq!(engine.state().combat.blockers_of(herald).len(), 2);
    assert_eq!(life(&engine, me()), mine + 21, "it was blocked already");
    walk_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain
            || matches!(e.pending(), Pending::ChooseNumber { .. })
    });
    assert_eq!(
        life(&engine, them()),
        theirs,
        "blocked, nothing gets through"
    );
}

/// Under the attacking player's own control it isn't a defending player's
/// creature, so it only stays on the battlefield (CR 509.4a).
#[test]
fn a_token_of_the_attacking_player_blocks_nothing() {
    let mut engine = bench_now(
        502,
        cards(CURSES),
        [Seat::with(&[BEAR, AMBUSHER]), Seat::default()],
    );
    let bear = field(&engine, BEAR);
    let theirs = life(&engine, them());
    attack_with(&mut engine, &[bear]);
    ambush(&mut engine, me(), bear);
    walk_until(&mut engine, |e| e.state().turn.phase == Phase::SecondMain);
    assert_eq!(guards(&engine).len(), 1);
    assert_eq!(life(&engine, them()), theirs - 2);
}

/// The Ward put onto the Bear, which then dies.
fn ward_loses_its_bear(back: &'static [AbilityDef]) -> (Bench, ObjectId) {
    let mut engine = bench_now(
        503,
        cards(back),
        [Seat::with(&[BEAR]).holding(&[WARD]), Seat::default()],
    );
    to_main(&mut engine, me());
    let (bear, ward) = (
        field(&engine, BEAR),
        the(&engine, ZoneLocation::Hand(me()), WARD),
    );
    engine
        .apply(me(), PlayerAction::CastSpell { card: ward })
        .expect("a free Aura");
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![bear],
                players: vec![],
            },
        )
        .expect("a creature");
    settle(&mut engine, me());
    move_to_graveyard(&mut engine, me(), bear);
    engine
        .apply(me(), PlayerAction::PassPriority)
        .expect("a pass");
    walk_until(&mut engine, |e| e.state().zones.stack_is_empty());
    (engine, ward)
}

/// The card comes back with its other face up, attached to the player.
#[test]
fn a_card_comes_back_as_its_other_face_on_a_player() {
    let (engine, ward) = ward_loses_its_bear(CURSES);
    let curse = engine.state().object(ward).expect("the card");
    assert_eq!(
        (curse.zone, curse.face_index, curse.attached_player()),
        (Zone::Battlefield, 1, Some(them()))
    );
}

/// An Aura that can't enchant what the effect names stays where it is
/// (CR 303.4i), and there it is its front face again (CR 712.6a).
#[test]
fn a_face_that_cannot_enchant_a_player_stays_in_the_graveyard() {
    let (engine, ward) = ward_loses_its_bear(MISMATCHED);
    let card = engine.state().object(ward).expect("the card");
    assert_eq!((card.zone, card.face_index), (Zone::Graveyard, 0));
}

/// "Each Aura you controlled that was attached to it", though the Aura itself
/// goes after its creature.
#[test]
fn what_was_attached_is_remembered_after_the_creature_left() {
    let mut engine = bench_now(
        504,
        cards(CURSES),
        [
            Seat::with(&[BEAR, COFFIN]).holding(&[WARD]),
            Seat::with(&[COFFIN]),
        ],
    );
    to_main(&mut engine, me());
    let (bear, ward) = (
        field(&engine, BEAR),
        the(&engine, ZoneLocation::Hand(me()), WARD),
    );
    let before = (life(&engine, me()), life(&engine, them()));
    engine
        .apply(me(), PlayerAction::CastSpell { card: ward })
        .expect("a free Aura");
    let aim = PlayerAction::ChooseTargets {
        objects: vec![bear],
        players: vec![],
    };
    engine.apply(me(), aim).expect("a creature");
    settle(&mut engine, me());
    move_to_graveyard(&mut engine, me(), bear);
    engine
        .apply(me(), PlayerAction::PassPriority)
        .expect("a pass");
    walk_until(&mut engine, |e| e.state().zones.stack_is_empty());
    assert_eq!(
        (life(&engine, me()), life(&engine, them())),
        (before.0 + 1, before.1),
        "one Aura, and it was yours"
    );
}

/// The rule holds in the extra turn and in no other: the Hourglass tapped now
/// stays tapped in it, and untaps in the turn after the opponent's.
#[test]
fn an_extra_turn_brings_its_own_rule_and_end_step() {
    let mut engine = bench_now(
        505,
        cards(CURSES),
        [Seat::with(&[HOURGLASS]), Seat::default()],
    );
    to_main(&mut engine, me());
    let glass = field(&engine, HOURGLASS);
    let mine = life(&engine, me());
    activate(&mut engine, me(), glass, 0);
    settle(&mut engine, me());
    activate(&mut engine, me(), glass, 1);
    settle(&mut engine, me());
    let tapped = |e: &Bench| {
        e.state()
            .object(glass)
            .is_some_and(|o| o.status.contains(crate::object::Status::TAPPED))
    };
    let first = engine.state().turn.number;
    walk_until(&mut engine, |e| {
        e.state().turn.number > first && holds_priority_in(e, me(), crate::turn::Step::Main)
    });
    assert_eq!(life(&engine, me()), mine + 1, "not this turn's end step");
    assert!(tapped(&engine), "the untap step was skipped");
    walk_until(&mut engine, |e| e.state().turn.active == them());
    assert_eq!(life(&engine, me()), mine + 6, "the extra turn's end step");
    walk_until(&mut engine, |e| {
        holds_priority_in(e, me(), crate::turn::Step::Main)
    });
    assert!(!tapped(&engine), "an ordinary turn again");
    assert_eq!(life(&engine, me()), mine + 6);
}

/// "The top creature card" lies under a card that is none; "if the top card is
/// a creature card" asks about that one card.
#[test]
fn the_top_creature_card_and_the_top_card_differ() {
    for (index, raised) in [(0, true), (1, false)] {
        let mut engine = bench_now(
            506,
            cards(CURSES),
            [
                Seat::with(&[DIGGER]),
                Seat::default().holding(&[BEAR, RELIC]),
            ],
        );
        to_main(&mut engine, me());
        for card in [BEAR, RELIC] {
            let card = the(&engine, ZoneLocation::Hand(them()), card);
            move_to_graveyard(&mut engine, them(), card);
        }
        let digger = field(&engine, DIGGER);
        activate(&mut engine, me(), digger, index);
        settle(&mut engine, me());
        let bears = objects(&engine, ZoneLocation::Battlefield, BEAR);
        assert_eq!(bears.len(), usize::from(raised));
        assert!(
            bears
                .iter()
                .all(|id| engine.state().object(*id).unwrap().controller == me())
        );
    }
}

/// "The permanent this is attached to" as the host of something else.
#[test]
fn the_host_of_the_source_is_a_host() {
    static BRINGS: &[AbilityDef] = &[
        baylee_cards_dsl::spell!(
            &[Effect::AttachSelf {
                target: TargetSpec::Object(&Filter::CREATURE),
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
        ),
        triggered!(
            Trigger::ETB,
            &[Effect::PutOntoBattlefieldAttached {
                subject: DefinedObjects::AllInZone {
                    zone: baylee_cards_dsl::ZoneSel::GraveyardYou,
                    filter: &Filter::HasSubtype(AURA),
                },
                host: AttachHost::HostOfSource,
                owner_control: false,
                tapped: false,
            }]
        ),
    ];
    const MANTLE: u32 = 99_509;
    let mut all = cards(CURSES);
    all.push(card(MANTLE, aura("Mantle"), KeywordSet::EMPTY, BRINGS));
    let mut engine = bench_now(
        507,
        all,
        [
            Seat::with(&[BEAR]).holding(&[WARD, MANTLE]),
            Seat::default(),
        ],
    );
    to_main(&mut engine, me());
    let hand = ZoneLocation::Hand(me());
    let (bear, ward, mantle) = (
        field(&engine, BEAR),
        the(&engine, hand, WARD),
        the(&engine, hand, MANTLE),
    );
    move_to_graveyard(&mut engine, me(), ward);
    engine
        .apply(me(), PlayerAction::CastSpell { card: mantle })
        .expect("a free Aura");
    let aim = PlayerAction::ChooseTargets {
        objects: vec![bear],
        players: vec![],
    };
    engine.apply(me(), aim).expect("a creature");
    settle(&mut engine, me());
    assert_eq!(engine.state().object(ward).unwrap().attached_to, Some(bear));
}
