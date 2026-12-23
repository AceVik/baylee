//! "… that's tapped and attacking that player" (`Effect::AttacksWhom`) and a
//! card that joins the attack once it has entered (`Effect::JoinAttack`),
//! against made-up cards and three seats.
use super::lane_triggers2_events::finish;
use super::*;
use baylee_cards_dsl::{
    Amount, DefinedObjects, DelayedStep, DelayedTriggerWhen, Duration, EnterModifier, Filter,
    Modifier, PeekPickDest, PeekRestDest, PlayerRel, TargetSpec, TokenDef, Trigger,
    TriggerRemember, static_ability, triggered,
};
use baylee_core::ids::Defender;

const HERALD: u32 = 99_760;
const MUSTER: u32 = 99_761;
const CUB: u32 = 99_762;
const SCOUT: u32 = 99_763;
const BEAR: u32 = 99_764;
const WALKER: u32 = 99_765;
const CHOOSY: u32 = 99_766;
const RIFT: u32 = 99_767;
const KNIGHT: u32 = 99_768;
const SCALES: u32 = 99_769;
const TWICE: u32 = 99_770;

const fn third() -> PlayerId {
    PlayerId::new(2)
}

static RECRUIT: TokenDef = TokenDef {
    name: "Recruit",
    types: TypeSet::CREATURE,
    power: Some(1),
    toughness: Some(1),
    ..TokenDef::DEFAULT
};
const A_RECRUIT: Effect = Effect::CreateTokenAttacking {
    token: &RECRUIT,
    amount: Amount::Fixed(1),
    sacrifice_at_next_end_step: false,
};
const fn attacks(whom: PlayerRel, or_planeswalker: bool) -> Effect {
    Effect::AttacksWhom {
        whom,
        or_planeswalker,
    }
}
const fn look(picked: &'static [Effect]) -> Effect {
    Effect::PeekAndReveal {
        library: PlayerRel::You,
        count: Amount::Fixed(3),
        reveal_all: false,
        reveal_chosen: false,
        filter: &Filter::CREATURE,
        min_pick: 0,
        max_pick: 1,
        picked: PeekPickDest::Battlefield { tapped: true },
        rest: PeekRestDest::BottomOfLibrary { random: true },
        if_picked: picked,
    }
}
const JOIN: Effect = Effect::JoinAttack(DefinedObjects::Spec(TargetSpec::EventObject));

/// "Whenever this creature attacks, create a Recruit that's tapped and
/// attacking that player."
static HERALDS: &[AbilityDef] = &[triggered!(
    Trigger::Attacks(&Filter::This),
    &[attacks(PlayerRel::DefendingPlayer, false), A_RECRUIT]
)];
/// "Whenever you attack, for each opponent, create a Recruit that's tapped
/// and attacking that player or a planeswalker they control."
static MUSTERS: &[AbilityDef] = &[triggered!(
    Trigger::OneOrMoreAttack(&Filter::YOUR_CREATURE),
    &[Effect::ForEachPlayer {
        players: PlayerRel::EachOpponent,
        effects: &[attacks(PlayerRel::EventPlayer, true), A_RECRUIT],
    }]
)];
/// "Whenever this creature attacks, look at the top three cards of your
/// library. You may put a creature card from among them onto the battlefield
/// tapped and attacking that player."
static CUBS: &[AbilityDef] = &[triggered!(
    Trigger::Attacks(&Filter::This),
    &[attacks(PlayerRel::DefendingPlayer, false), look(&[JOIN])]
)];
/// The same, attacking whatever its controller likes.
static SCOUTS: &[AbilityDef] = &[triggered!(
    Trigger::Attacks(&Filter::This),
    &[look(&[JOIN])]
)];

/// "… onto the battlefield tapped and attacking. It gains indestructible until
/// end of turn. Return that creature to its owner's hand at end of combat."
static KNIGHTS: &[AbilityDef] = &[triggered!(
    Trigger::Attacks(&Filter::This),
    &[Effect::CaptureAffected {
        first: &[look(&[JOIN])],
        then: &[
            Effect::PumpFilter {
                filter: &Filter::IsRemembered,
                controlled_by: None,
                power: Amount::Fixed(0),
                toughness: Amount::Fixed(0),
                keywords: KeywordSet::INDESTRUCTIBLE,
                duration: Duration::UntilEndOfTurn,
            },
            Effect::ForEachRemembered {
                filter: &Filter::Any,
                effects: &[Effect::RegisterDelayedTrigger {
                    when: DelayedTriggerWhen::AtStep {
                        step: DelayedStep::CombatEnd,
                        whose: None,
                        this_turn_only: false,
                        recurring: false,
                    },
                    condition: None,
                    targets: None,
                    remember: TriggerRemember::EventObject,
                    effects: &[Effect::ReturnToHand {
                        target: TargetSpec::EventObject,
                    }],
                }],
            },
        ],
    }]
)];

/// "If one or more counters would be put on a creature you control, that many
/// plus one are": every creature's entry waits for what that does to it.
static MORE_COUNTERS: &[AbilityDef] = &[static_ability!(
    Filter::YOUR_CREATURE,
    Modifier::AdditionalCounterPlacement { n: 1 }
)];
/// "… create a Recruit that's tapped and attacking that player. Create a
/// Recruit that's tapped and attacking."
static TWO_SENTENCES: &[AbilityDef] = &[triggered!(
    Trigger::Attacks(&Filter::This),
    &[
        attacks(PlayerRel::DefendingPlayer, false),
        A_RECRUIT,
        A_RECRUIT
    ]
)];

/// "Exile any number of target permanents. Return those cards to the
/// battlefield under their owner's control at the beginning of the next end
/// step. If a land enters this way, it enters tapped."
static RIFTS: &[AbilityDef] = &[free(
    &[
        Effect::exile(TargetSpec::Object(&Filter::Any)),
        Effect::AtNextEndStepIfStillExiled {
            effects: &[Effect::ReturnExiledGroupLandsTapped],
        },
    ],
    Some(TargetReq {
        min: 0,
        max: u8::MAX,
        ..TargetReq::one(TargetSpec::Object(&Filter::Any))
    }),
)];

fn cards() -> Vec<&'static CardDef> {
    let plain = |index, face, abilities| card(index, face, KeywordSet::EMPTY, abilities);
    let small = |name| creature_face(name, "{0}", 1, 1);
    vec![
        plain(HERALD, small("Herald"), HERALDS),
        plain(MUSTER, face("Muster", "{0}", TypeSet::ENCHANTMENT), MUSTERS),
        plain(CUB, small("Cub"), CUBS),
        plain(SCOUT, small("Scout"), SCOUTS),
        plain(KNIGHT, small("Knight"), KNIGHTS),
        plain(BEAR, small("Bear"), &[]),
        plain(
            SCALES,
            face("Scales", "{0}", TypeSet::ENCHANTMENT),
            MORE_COUNTERS,
        ),
        plain(TWICE, small("Twice"), TWO_SENTENCES),
        plain(
            WALKER,
            FaceDef {
                loyalty: Some(9),
                ..face("Walker", "{0}", TypeSet::PLANESWALKER)
            },
            &[],
        ),
        plain(RIFT, face("Rift", "{0}", TypeSet::ENCHANTMENT), RIFTS),
        plain(
            CHOOSY,
            FaceDef {
                enter_modifiers: &[EnterModifier::ChooseColor],
                ..small("Choosy")
            },
            &[],
        ),
    ]
}

fn attack(engine: &mut Bench, with: u32, whom: Defender) {
    walk_until(
        engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == me()),
    );
    let creature = the(engine, ZoneLocation::Battlefield, with);
    engine
        .apply(
            me(),
            PlayerAction::DeclareAttackers {
                attackers: vec![(creature, whom)],
            },
        )
        .expect("a legal attack");
}

fn board<const N: usize>(seed: u64, seats: [Seat; N]) -> Bench {
    let mut engine = bench(seed, cards(), seats);
    to_main(&mut engine, me());
    engine
}

/// The card in hand goes on top of a library of lands.
fn put_on_top(engine: &mut Bench, card: u32) {
    let id = the(engine, ZoneLocation::Hand(me()), card);
    engine
        .dev_state_mut(me())
        .expect("dev commands")
        .move_object(
            id,
            ZoneLocation::Library(me()),
            ZonePosition::Top,
            crate::event::Cause::DevCommand,
        )
        .expect("the top of the library");
}

/// What each attacker but the declared one attacks.
fn joined(engine: &Bench, declared: u32) -> Vec<Defender> {
    let declared = the(engine, ZoneLocation::Battlefield, declared);
    engine
        .state()
        .combat
        .attackers()
        .iter()
        .filter(|attacker| attacker.creature != declared)
        .map(|attacker| attacker.defending)
        .collect()
}

/// Passes until something but priority is asked or the attack step is over.
fn resolve(engine: &mut Bench) -> Pending {
    for _ in 0..20 {
        let pending = engine.pending().clone();
        match pending {
            Pending::Priority { player, .. } if !engine.state().zones.stack_is_empty() => {
                engine
                    .apply(player, PlayerAction::PassPriority)
                    .expect("a pass");
            }
            _ => return pending,
        }
    }
    panic!("the stack never empties");
}

/// Nobody is asked: the token attacks whom the creature attacks (CR 508.4).
#[test]
fn a_token_attacks_the_player_the_sentence_names() {
    for whom in [them(), third()] {
        let mut engine = board(
            760,
            [
                Seat::with(&[HERALD]),
                Seat::with(&[WALKER]),
                Seat::with(&[WALKER]),
            ],
        );
        attack(&mut engine, HERALD, Defender::Player(whom));
        assert!(matches!(resolve(&mut engine), Pending::Priority { .. }));
        assert_eq!(joined(&engine, HERALD), [Defender::Player(whom)]);
    }
}

/// CR 508.4a: that player has left, so the token enters and never attacks.
#[test]
fn a_player_who_left_is_not_attacked() {
    let mut engine = board(
        761,
        [Seat::with(&[HERALD]), Seat::default(), Seat::default()],
    );
    attack(&mut engine, HERALD, Defender::Player(third()));
    engine
        .apply(third(), PlayerAction::Concede)
        .expect("a player may leave");
    assert!(matches!(resolve(&mut engine), Pending::Priority { .. }));
    assert!(joined(&engine, HERALD).is_empty());
    let tokens = engine
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .filter(|id| {
            engine
                .state()
                .object(**id)
                .is_some_and(|o| o.card.is_none())
        })
        .count();
    assert_eq!(tokens, 1);
}

/// "For each opponent … that player or a planeswalker they control": one
/// each, and the choice is only between that player and their planeswalker.
#[test]
fn each_opponent_or_their_planeswalker_is_attacked() {
    for walks in [false, true] {
        let mut engine = board(
            762,
            [
                Seat::with(&[MUSTER, BEAR, WALKER]),
                Seat::with(&[WALKER]),
                Seat::default(),
            ],
        );
        let walker = objects(&engine, ZoneLocation::Battlefield, WALKER)
            .into_iter()
            .find(|&id| {
                engine
                    .state()
                    .object(id)
                    .is_some_and(|o| o.controller == them())
            })
            .expect("their planeswalker");
        attack(&mut engine, BEAR, Defender::Player(third()));
        let Pending::ChooseCards {
            player, options, ..
        } = resolve(&mut engine)
        else {
            panic!("no choice asked: {:?}", engine.pending());
        };
        assert_eq!((player, options), (me(), vec![walker]));
        let objects = if walks { vec![walker] } else { vec![] };
        engine
            .apply(me(), PlayerAction::ChooseObjects { objects })
            .expect("an answer");
        assert!(matches!(resolve(&mut engine), Pending::Priority { .. }));
        let first = if walks {
            Defender::Planeswalker(walker)
        } else {
            Defender::Player(them())
        };
        assert_eq!(joined(&engine, BEAR), [first, Defender::Player(third())]);
    }
}

/// The card picked attacks that player; without a pick nothing joins, and a
/// permanent that is no attacker's sentence does not name one.
#[test]
fn a_card_put_onto_the_battlefield_joins_the_attack() {
    for (source, card, picks) in [
        (CUB, BEAR, true),
        (CUB, BEAR, false),
        (CUB, CHOOSY, true),
        (SCOUT, BEAR, true),
    ] {
        let mut engine = board(
            763,
            [
                Seat::with(&[source]).holding(&[card]),
                Seat::default(),
                Seat::default(),
            ],
        );
        put_on_top(&mut engine, card);
        let before = life(&engine, third());
        attack(&mut engine, source, Defender::Player(third()));
        let mut asked_whom = false;
        for _ in 0..30 {
            match resolve(&mut engine) {
                Pending::ChooseCards { options, .. } => {
                    assert_eq!(options.len(), 1, "only the creature card");
                    let objects = if picks { options } else { vec![] };
                    engine
                        .apply(me(), PlayerAction::ChooseObjects { objects })
                        .expect("a pick");
                }
                Pending::ChooseColor { .. } => {
                    engine
                        .apply(
                            me(),
                            PlayerAction::ChooseColor(baylee_core::mana::ManaColor::Red),
                        )
                        .expect("a color");
                }
                Pending::ChoosePlayer { options, .. } => {
                    asked_whom = true;
                    assert_eq!(options, [them(), third()]);
                    engine
                        .apply(me(), PlayerAction::ChoosePlayer(third()))
                        .expect("a player");
                }
                _ => break,
            }
        }
        assert_eq!(asked_whom, source == SCOUT, "{source}");
        let expected = if picks {
            vec![Defender::Player(third())]
        } else {
            vec![]
        };
        assert_eq!(joined(&engine, source), expected, "{source} {card}");
        finish(&mut engine);
        walk_until(&mut engine, |e| {
            matches!(e.pending(), Pending::Priority { .. })
                && e.state().turn.phase != crate::turn::Phase::Combat
        });
        assert_eq!(before - life(&engine, third()), 1 + i32::from(picks));
    }
}

/// What the sentence says of "it" is said of the card picked, and of none of
/// the cards that went to the bottom.
#[test]
fn only_the_card_picked_is_meant_by_it() {
    let mut engine = board(
        765,
        [Seat::with(&[KNIGHT]).holding(&[BEAR]), Seat::default()],
    );
    put_on_top(&mut engine, BEAR);
    attack(&mut engine, KNIGHT, Defender::Player(them()));
    let Pending::ChooseCards { options, .. } = resolve(&mut engine) else {
        panic!("no pick asked: {:?}", engine.pending());
    };
    engine
        .apply(me(), PlayerAction::ChooseObjects { objects: options })
        .expect("a pick");
    assert!(matches!(resolve(&mut engine), Pending::Priority { .. }));
    assert_eq!(joined(&engine, KNIGHT), [Defender::Player(them())]);
    let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
    let indestructible = |engine: &Bench| {
        engine
            .state()
            .battlefield_seen()
            .filter(|&id| {
                engine.state().object(id).is_some_and(|o| {
                    o.characteristics()
                        .keywords
                        .contains(KeywordSet::INDESTRUCTIBLE)
                })
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(indestructible(&engine), [bear]);
    let hand = |engine: &Bench| engine.state().zones.list(ZoneLocation::Hand(me())).clone();
    let (before, library) = (
        hand(&engine),
        engine.state().zones.list(ZoneLocation::Library(me())).len(),
    );
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::Priority { .. })
            && e.state().turn.phase != crate::turn::Phase::Combat
    });
    assert_eq!(hand(&engine).len(), before.len() + 1);
    the(&engine, ZoneLocation::Hand(me()), BEAR);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Library(me())).len(),
        library
    );
}

/// The land comes back tapped and the creature untapped, whichever way each
/// left, and only as the end step begins.
#[test]
fn only_a_land_comes_back_tapped() {
    let mut engine = board(764, [Seat::with(&[RIFT, BEAR, forest()]), Seat::default()]);
    let find = |engine: &Bench, index| the(engine, ZoneLocation::Battlefield, index);
    let (rift, bear, land) = (
        find(&engine, RIFT),
        find(&engine, BEAR),
        find(&engine, forest()),
    );
    {
        let state = engine.dev_state_mut(me()).expect("dev commands");
        state.set_tapped(bear, true);
        state.set_tapped(land, false);
    }
    activate(&mut engine, me(), rift, 0);
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![bear, land],
                players: vec![],
            },
        )
        .expect("two targets");
    finish(&mut engine);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Exile(me())).len(),
        2
    );
    walk_until(&mut engine, |e| {
        e.state().turn.step == crate::turn::Step::End
            && e.state().zones.stack_is_empty()
            && e.state().zones.list(ZoneLocation::Exile(me())).is_empty()
    });
    let tapped = |index| {
        engine
            .state()
            .object(find(&engine, index))
            .is_some_and(|o| o.status.contains(crate::object::Status::TAPPED))
    };
    assert_eq!([BEAR, forest()].map(tapped), [false, true]);
}

/// While a permanent that adds counters is out, a creature's entry waits. "It"
/// is the creature that enters all the same: it attacks, and what else the
/// sentence says of it is done to it. Below rules revision 6 "it" was the card
/// in the library, which was no more.
#[test]
fn a_creature_whose_entry_waits_still_joins_the_attack() {
    let revision = baylee_core::preset::RULES_REVISION;
    for (revision, source) in [(5, CUB), (revision, CUB), (revision, KNIGHT)] {
        let mut engine = bench_at(
            revision,
            766,
            cards(),
            [
                Seat::with(&[source, SCALES]).holding(&[BEAR]),
                Seat::default(),
            ],
        );
        to_main(&mut engine, me());
        put_on_top(&mut engine, BEAR);
        attack(&mut engine, source, Defender::Player(them()));
        let Pending::ChooseCards { options, .. } = resolve(&mut engine) else {
            panic!("no pick asked: {:?}", engine.pending());
        };
        engine
            .apply(me(), PlayerAction::ChooseObjects { objects: options })
            .expect("a pick");
        assert!(matches!(resolve(&mut engine), Pending::Priority { .. }));
        let expected = if revision < 6 {
            vec![]
        } else {
            vec![Defender::Player(them())]
        };
        assert_eq!(joined(&engine, source), expected, "{source} {revision}");
        let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
        let bear = engine.state().object(bear).expect("the bear");
        assert_eq!(
            bear.characteristics()
                .keywords
                .contains(KeywordSet::INDESTRUCTIBLE),
            source == KNIGHT
        );
    }
}

/// "Attacking that player" is said of the first Recruit only: whom the second
/// attacks is its controller's to choose (CR 508.4).
#[test]
fn the_next_sentence_does_not_inherit_whom_to_attack() {
    let mut engine = board(
        767,
        [Seat::with(&[TWICE]), Seat::default(), Seat::default()],
    );
    attack(&mut engine, TWICE, Defender::Player(third()));
    let Pending::ChoosePlayer { player, options } = resolve(&mut engine) else {
        panic!("no player asked: {:?}", engine.pending());
    };
    assert_eq!((player, options), (me(), vec![them(), third()]));
    engine
        .apply(me(), PlayerAction::ChoosePlayer(them()))
        .expect("a player");
    assert!(matches!(resolve(&mut engine), Pending::Priority { .. }));
    assert_eq!(
        joined(&engine, TWICE),
        [Defender::Player(third()), Defender::Player(them())]
    );
}
