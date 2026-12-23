//! What four cards of the newest sets asked for: the opponent whose turn it
//! is as a target, one choice over a hand and a targeted creature, one card
//! of each card type whose copies are cast within a total, and a number of
//! full graveyards.

use super::*;
use crate::zone::{Zone, ZoneLocation};
use baylee_cards_dsl::prelude::{spell, triggered};
use baylee_cards_dsl::{
    Amount, AmountCmp, ChooseMove, ChooseZone, Condition, DefenderIs, Filter, PlayCostMode,
    PlayCount, PlaySource, PlayerRel, TargetConstraint, TargetRelation, TargetSpec, Trigger,
    ZoneRef,
};

const DRIVER: u32 = 99_600;
const BOLT: u32 = 99_601;
const LAND: u32 = 99_602;
const BODY: u32 = 99_603;
const KILL: u32 = 99_604;
const HOLDER: u32 = 99_605;
const TOOL: u32 = 99_606;
const TOOL_BODY: u32 = 99_607;
const LAW: u32 = 99_608;
const RITE: u32 = 99_609;
const BIG: u32 = 99_610;
const MAYOR: u32 = 99_611;

const fn seat(n: u8) -> PlayerId {
    PlayerId::new(n)
}

fn plain(index: u32, face: FaceDef, abilities: &'static [AbilityDef]) -> &'static CardDef {
    card(index, face, KeywordSet::EMPTY, abilities)
}

fn choose(engine: &mut Bench, player: PlayerId, objects: Vec<ObjectId>) {
    engine
        .apply(player, PlayerAction::ChooseObjects { objects })
        .expect("the answer is one of those offered");
}

/// "{0}: Target opponent whose turn it is may cast a spell from their hand
/// without paying its mana cost. If they do, you copy that spell. You may
/// choose new targets for the copy. If they don't, you draw a card."
static THEIR_SPELL: &[AbilityDef] = &[free(
    &[Effect::CaptureAffected {
        first: &[Effect::Play {
            source: PlaySource::Zone {
                zone: ZoneRef::Hand,
                owner: PlayerRel::Chosen,
            },
            filter: &Filter::Any,
            controller: PlayerRel::Chosen,
            count: PlayCount::One,
            cost: PlayCostMode::WithoutPayingManaCost,
            cast_only: true,
            copy: false,
            exile_instead_of_graveyard: false,
            optional: true,
        }],
        then: &[
            Effect::ForEachRemembered {
                filter: &Filter::Any,
                effects: &[Effect::CopySpellOrAbility {
                    target: TargetSpec::EventObject,
                    controller: PlayerRel::You,
                    amount: Amount::Fixed(1),
                    mods: &[],
                    may_choose_new_targets: true,
                }],
            },
            Effect::IfCondition {
                condition: Condition::AmountCompare {
                    left: &Amount::RememberedCount,
                    op: AmountCmp::Equal,
                    right: &Amount::Fixed(0),
                },
                then: &[Effect::draw(1)],
                otherwise: &[],
            },
        ],
    }],
    Some(TargetReq::one(TargetSpec::ActiveOpponent)),
)];
static HITS: &[AbilityDef] = &[spell!(
    &[Effect::DealDamage {
        amount: Amount::Fixed(3),
        target: TargetSpec::AnyPlayer,
    }],
    targets = Some(TargetReq::one(TargetSpec::AnyPlayer))
)];

/// Three seats, the driver with the first one, and the second one's main
/// phase with the first holding priority.
fn on_their_turn() -> Bench {
    let mut engine = bench_now(
        7441,
        vec![
            plain(
                DRIVER,
                face("Driver", "{0}", TypeSet::ARTIFACT),
                THEIR_SPELL,
            ),
            plain(BOLT, face("Lane Bolt", "{4}{R}", TypeSet::INSTANT), HITS),
            plain(LAND, face("Lane Land", "", TypeSet::LAND), &[]),
        ],
        [
            Seat::with(&[DRIVER]).at(20),
            Seat::with(&[]).holding(&[BOLT, LAND]).at(20),
            Seat::with(&[]).holding(&[BOLT]).at(20),
        ],
    );
    to_main(&mut engine, me());
    let driver = the(&engine, ZoneLocation::Battlefield, DRIVER);
    assert!(
        !offer(&engine).1.abilities.contains(&(driver, 0)),
        "nobody whose turn it is on one's own turn"
    );
    walk_until(&mut engine, |e| {
        e.state().turn.active == seat(1)
            && e.state().turn.step == crate::turn::Step::Main
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == me())
    });
    activate(&mut engine, me(), driver, 0);
    let Pending::ChooseTargets {
        player,
        options,
        player_options,
        min,
        max,
        ..
    } = engine.pending().clone()
    else {
        panic!("one player is the target: {:?}", engine.pending())
    };
    assert_eq!(
        (player, options, player_options, min, max),
        (me(), vec![], vec![seat(1)], 1, 1)
    );
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![seat(1)],
            },
        )
        .expect("their turn");
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    engine
}

/// The active opponent alone is a target and answers the offer; what they
/// cast is copied for the ability's controller, who aims the copy anew.
#[test]
fn the_opponent_whose_turn_it_is_casts_and_the_spell_is_copied() {
    let mut engine = on_their_turn();
    let bolt = the(&engine, ZoneLocation::Hand(seat(1)), BOLT);
    let Pending::ChooseCards {
        player,
        options,
        min,
        ..
    } = engine.pending().clone()
    else {
        unreachable!("walked to it")
    };
    assert_eq!((player, options, min), (seat(1), vec![bolt], 0));
    let drawn = engine.state().zones.list(ZoneLocation::Hand(me())).len();
    choose(&mut engine, seat(1), vec![bolt]);
    let aim = |engine: &mut Bench, who: PlayerId, at: PlayerId| {
        walk_until(engine, |e| {
            matches!(
                e.pending(),
                Pending::ChooseTargets { .. } | Pending::ChoosePlayer { .. }
            )
        });
        let answer = match engine.pending() {
            Pending::ChoosePlayer { .. } => PlayerAction::ChoosePlayer(at),
            _ => PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![at],
            },
        };
        engine.apply(who, answer).expect("a player to aim at");
    };
    aim(&mut engine, seat(1), me());
    aim(&mut engine, me(), seat(2));
    settle(&mut engine, me());
    assert_eq!(
        [0, 1, 2].map(|n| life(&engine, seat(n))),
        [17, 20, 17],
        "the spell where they aimed it, the copy where its controller did"
    );
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(me())).len(),
        drawn,
        "and no card for it"
    );
}

#[test]
fn the_opponent_who_casts_nothing_leaves_a_card() {
    let mut engine = on_their_turn();
    let hand = |engine: &Bench| engine.state().zones.list(ZoneLocation::Hand(me())).len();
    let before = hand(&engine);
    choose(&mut engine, seat(1), vec![]);
    settle(&mut engine, me());
    assert_eq!(hand(&engine), before + 1);
    assert_eq!([0, 1, 2].map(|n| life(&engine, seat(n))), [20; 3]);
}

/// "When this enters, choose target opponent and up to one target creature
/// they control. They reveal their hand. You may exile a nonland card from
/// their hand or the chosen creature until this leaves the battlefield."
static TAKES: &[AbilityDef] = &[triggered!(
    Trigger::ETB,
    &[
        Effect::RevealHand {
            who: PlayerRel::Chosen,
        },
        Effect::IfCondition {
            condition: Condition::SourceInZone(ZoneRef::Battlefield),
            then: &[Effect::CaptureAffected {
                first: &[Effect::ChooseCard {
                    chooser: PlayerRel::You,
                    zone: ChooseZone::HandOrTargets(PlayerRel::Chosen),
                    filter: &Filter::NONLAND,
                    min: 0,
                    max: Amount::Fixed(1),
                    movement: ChooseMove::Exile,
                    then: &[],
                }],
                then: &[Effect::HoldRememberedWhereFound],
            }],
            otherwise: &[],
        },
    ],
    targets = Some(TargetReq::one(TargetSpec::AnyOpponent)),
    second_targets = Some(TargetReq::up_to_one(
        TargetSpec::ObjectOfFirstTargetsPlayer(&Filter::CREATURE)
    ))
)];
static KILLS: &[AbilityDef] = &[
    free(
        &[Effect::destroy(TargetSpec::Object(&Filter::CREATURE))],
        Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
    ),
    free(
        &[Effect::blink_to_owner(TargetSpec::Object(
            &Filter::CREATURE,
        ))],
        Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
    ),
];

/// The holder is cast, its trigger aimed at the opponent and at their
/// creature or at nothing, and the choice asked.
fn holding(seed: u64, creature: bool) -> Bench {
    let mut engine = holder_enters(baylee_core::preset::RULES_REVISION, seed);
    aim_holder(&mut engine, creature);
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    engine
}

fn holder_enters(revision: u16, seed: u64) -> Bench {
    let mut engine = bench_at(
        revision,
        seed,
        vec![
            plain(HOLDER, creature_face("Lane Holder", "{0}", 2, 2), TAKES),
            plain(BODY, creature_face("Lane Body", "{1}", 2, 2), &[]),
            plain(LAND, face("Lane Land", "", TypeSet::LAND), &[]),
            plain(KILL, face("Lane Kill", "{0}", TypeSet::ARTIFACT), KILLS),
        ],
        [
            Seat::with(&[KILL]).holding(&[HOLDER]),
            Seat::with(&[BODY]).holding(&[BODY, LAND]),
        ],
    );
    to_main(&mut engine, me());
    let holder = the(&engine, ZoneLocation::Hand(me()), HOLDER);
    engine
        .apply(me(), PlayerAction::CastSpell { card: holder })
        .expect("it costs nothing");
    engine
}

/// The next trigger of a holder is put on the stack with its targets.
fn aim_holder(engine: &mut Bench, creature: bool) {
    walk_until(engine, |e| {
        matches!(
            e.pending(),
            Pending::ChoosePlayer { .. } | Pending::ChooseTargets { .. }
        )
    });
    let first = match engine.pending() {
        Pending::ChoosePlayer { .. } => PlayerAction::ChoosePlayer(them()),
        _ => PlayerAction::ChooseTargets {
            objects: vec![],
            players: vec![them()],
        },
    };
    engine.apply(me(), first).expect("the opponent");
    let body = the(engine, ZoneLocation::Battlefield, BODY);
    walk_until(engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: if creature { vec![body] } else { vec![] },
                players: vec![],
            },
        )
        .expect("up to one creature");
}

/// The artifact does `ability` to the holder.
fn at_the_holder(engine: &mut Bench, ability: u32) {
    let holder = the(engine, ZoneLocation::Battlefield, HOLDER);
    let kill = the(engine, ZoneLocation::Battlefield, KILL);
    activate(engine, me(), kill, ability);
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![holder],
                players: vec![],
            },
        )
        .expect("a creature");
}

fn offered(engine: &Bench) -> (Vec<ObjectId>, u8, u8) {
    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        ..
    } = engine.pending().clone()
    else {
        panic!("a choice of cards: {:?}", engine.pending())
    };
    assert_eq!(player, me());
    (options, min, max)
}

/// The holder dies, and its trigger's card goes back.
fn release(engine: &mut Bench) {
    at_the_holder(engine, 0);
    settle(engine, me());
}

/// One question over both: a card of the hand that is no land, and the chosen
/// creature. Each goes back to where it was when the holder leaves.
#[test]
fn one_choice_takes_from_the_hand_or_the_chosen_creature() {
    for from_hand in [true, false] {
        let mut engine = holding(7442, true);
        let held = the(&engine, ZoneLocation::Hand(them()), BODY);
        let body = the(&engine, ZoneLocation::Battlefield, BODY);
        assert_eq!(offered(&engine), (vec![held, body], 0, 1));
        let (taken, home) = if from_hand {
            (held, Zone::Hand)
        } else {
            (body, Zone::Battlefield)
        };
        choose(&mut engine, me(), vec![taken]);
        settle(&mut engine, me());
        let zone = |engine: &Bench| engine.state().object(taken).expect("a card").zone;
        assert_eq!(zone(&engine), Zone::Exile);
        release(&mut engine);
        assert_eq!(zone(&engine), home);
        assert_eq!(
            engine.state().object(taken).expect("a card").controller,
            them()
        );
    }
}

/// Without a creature the hand alone is asked, and nothing need be taken.
#[test]
fn no_creature_chosen_leaves_the_hand_and_no_answer_takes_nothing() {
    let mut engine = holding(7443, false);
    let held = the(&engine, ZoneLocation::Hand(them()), BODY);
    assert_eq!(offered(&engine), (vec![held], 0, 1));
    choose(&mut engine, me(), vec![]);
    settle(&mut engine, me());
    assert_eq!(
        engine.state().object(held).expect("a card").zone,
        Zone::Hand
    );
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Exile(them())).len(),
        0
    );
}

const MINE: TargetSpec = TargetSpec::CardInGraveyard(&Filter::NONLAND, PlayerRel::You);

/// "Exile up to one target nonland card of each card type from your
/// graveyard. Copy those cards. You may cast any number of spells with total
/// mana value 6 or less from among the copies without paying their mana
/// costs."
static ONE_OF_EACH: &[AbilityDef] = &[free(
    &[
        Effect::exile(MINE),
        Effect::Play {
            source: PlaySource::Subject(MINE),
            filter: &Filter::Any,
            controller: PlayerRel::You,
            count: PlayCount::All,
            cost: PlayCostMode::WithoutPayingWithinTotal(6),
            cast_only: true,
            copy: true,
            exile_instead_of_graveyard: false,
            optional: true,
        },
    ],
    Some(
        TargetReq::up_to(MINE, 8)
            .with_constraint(TargetConstraint::Related(TargetRelation::OneOfEachCardType)),
    ),
)];
static GAINS: &[AbilityDef] = &[spell!(&[Effect::GainLife {
    amount: Amount::Fixed(1)
}])];

/// A graveyard with an artifact, an artifact creature, a creature, an
/// enchantment, a sorcery and a land in it.
fn six_in_a_graveyard(seed: u64) -> (Bench, [ObjectId; 6]) {
    let mut engine = bench_now(
        seed,
        vec![
            plain(
                DRIVER,
                face("Driver", "{0}", TypeSet::ARTIFACT),
                ONE_OF_EACH,
            ),
            plain(TOOL, face("Lane Tool", "{1}", TypeSet::ARTIFACT), &[]),
            plain(
                TOOL_BODY,
                FaceDef {
                    types: TypeSet::ARTIFACT.union(TypeSet::CREATURE),
                    ..creature_face("Lane Tool Body", "{3}", 1, 1)
                },
                &[],
            ),
            plain(BIG, creature_face("Lane Giant", "{4}", 5, 5), &[]),
            plain(LAW, face("Lane Law", "{2}", TypeSet::ENCHANTMENT), &[]),
            plain(RITE, face("Lane Rite", "{3}", TypeSet::SORCERY), GAINS),
            plain(LAND, face("Lane Land", "", TypeSet::LAND), &[]),
        ],
        [
            Seat::with(&[DRIVER]).holding(&[TOOL, TOOL_BODY, BIG, LAW, RITE, LAND]),
            Seat::with(&[]),
        ],
    );
    to_main(&mut engine, me());
    let cards = [TOOL, TOOL_BODY, BIG, LAW, RITE, LAND]
        .map(|index| the(&engine, ZoneLocation::Hand(me()), index));
    for card in cards {
        move_to_graveyard(&mut engine, me(), card);
    }
    let driver = the(&engine, ZoneLocation::Battlefield, DRIVER);
    activate(&mut engine, me(), driver, 0);
    (engine, cards)
}

fn targets_left(engine: &Bench) -> Vec<ObjectId> {
    let Pending::ChooseTargets { options, min, .. } = engine.pending() else {
        panic!("a target: {:?}", engine.pending())
    };
    assert_eq!(*min, 0, "up to one of each");
    options.clone()
}

fn aim(engine: &mut Bench, objects: Vec<ObjectId>) {
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects,
                players: vec![],
            },
        )
        .expect("a card that may join them");
}

/// A card of two types stands for one of them: with the artifact and the
/// artifact creature chosen, the creature has no type left to stand for.
#[test]
fn one_target_of_each_card_type_is_a_matching() {
    let (mut engine, [tool, tool_body, big, law, rite, _land]) = six_in_a_graveyard(7444);
    assert_eq!(targets_left(&engine), vec![tool, tool_body, big, law, rite]);
    aim(&mut engine, vec![tool_body]);
    assert_eq!(targets_left(&engine), vec![tool, big, law, rite]);
    aim(&mut engine, vec![tool]);
    assert_eq!(
        targets_left(&engine),
        vec![law, rite],
        "it is the creature now"
    );
}

/// The copies are cast one after another, each for nothing, while what is
/// left of the six allows it; the cards themselves stay in exile, and a copy
/// of a permanent spell becomes a token.
#[test]
fn copies_are_cast_within_a_total() {
    let (mut engine, [tool, _tool_body, big, law, rite, _land]) = six_in_a_graveyard(7445);
    for card in [tool, big, law, rite] {
        aim(&mut engine, vec![card]);
    }
    if let Pending::ChooseTargets { .. } = engine.pending() {
        aim(&mut engine, vec![]);
    }
    let before = life(&engine, me());
    let next = |engine: &mut Bench| {
        walk_until(engine, |e| {
            matches!(e.pending(), Pending::ChooseCards { .. })
        });
        offered(engine).0
    };
    assert_eq!(next(&mut engine), vec![tool, big, law, rite]);
    choose(&mut engine, me(), vec![rite]);
    assert_eq!(next(&mut engine), vec![tool, law], "three are left");
    choose(&mut engine, me(), vec![law]);
    assert_eq!(next(&mut engine), vec![tool], "one is left");
    choose(&mut engine, me(), vec![tool]);
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), before + 1);
    for card in [tool, big, law, rite] {
        assert_eq!(
            engine.state().object(card).expect("a card").zone,
            Zone::Exile
        );
    }
    // A token has no card, so it is known by its name.
    let mut tokens: Vec<String> = engine
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .filter_map(|&id| engine.state().object(id))
        .filter(|object| !object.is_card())
        .map(|object| {
            let name = object.characteristics().name;
            engine.state().names.get(name).to_string()
        })
        .collect();
    tokens.sort();
    assert_eq!(tokens, ["Lane Law", "Lane Tool"]);
}

/// "Whenever a player loses life, that player mills that many cards. When
/// this creature dies, draw a card for each graveyard with seven or more
/// cards in it": it is itself one of the seven by then.
#[test]
fn a_death_draws_for_each_full_graveyard() {
    static MILLS_AND_DRAWS: &[AbilityDef] = &[
        triggered!(
            Trigger::LosesLife(PlayerRel::EachPlayer),
            &[Effect::Mill {
                amount: Amount::EventAmount,
                target: PlayerRel::EventPlayer,
            }]
        ),
        triggered!(
            Trigger::Dies(&Filter::This),
            &[Effect::DrawCards {
                amount: Amount::PlayersWho(
                    PlayerRel::EachPlayer,
                    DefenderIs::PlayerWithGraveyardOf(7)
                ),
            }]
        ),
    ];
    const fn loses(n: u32, target: PlayerRel) -> Effect {
        Effect::LoseLife {
            amount: Amount::Fixed(n),
            target,
        }
    }
    static DRIVES: &[AbilityDef] = &[
        free(&[loses(6, PlayerRel::You)], None),
        free(&[loses(6, PlayerRel::EachOpponent)], None),
        free(&[loses(1, PlayerRel::EachOpponent)], None),
        free(&[Effect::destroy_all(&Filter::CREATURE)], None),
    ];
    // What happens first, how full the graveyards are then, and what is drawn.
    for (deeds, full, drawn) in [
        (&[][..], [0, 0], 0),
        (&[0, 1][..], [6, 6], 1),
        (&[0, 1, 2][..], [6, 7], 2),
        (&[1, 2][..], [0, 7], 1),
    ] {
        let mut engine = bench_now(
            7447,
            vec![
                plain(DRIVER, face("Driver", "{0}", TypeSet::ARTIFACT), DRIVES),
                plain(
                    MAYOR,
                    creature_face("Lane Mayor", "{1}{B}{B}", 3, 2),
                    MILLS_AND_DRAWS,
                ),
            ],
            [Seat::with(&[DRIVER, MAYOR]).at(40), Seat::with(&[]).at(40)],
        );
        to_main(&mut engine, me());
        let driver = the(&engine, ZoneLocation::Battlefield, DRIVER);
        let drive = |engine: &mut Bench, ability: u32| {
            activate(engine, me(), driver, ability);
            settle(engine, me());
        };
        for &deed in deeds {
            drive(&mut engine, deed);
        }
        let held = |engine: &Bench, zone: ZoneLocation| engine.state().zones.list(zone).len();
        assert_eq!(
            [0, 1].map(|n| held(&engine, ZoneLocation::Graveyard(seat(n)))),
            full,
            "each milled as much as they lost"
        );
        let before = held(&engine, ZoneLocation::Hand(me()));
        drive(&mut engine, 3);
        assert_eq!(
            held(&engine, ZoneLocation::Hand(me())),
            before + drawn,
            "after {deeds:?}"
        );
    }
}

/// The holder leaves and comes back while its first trigger waits: the
/// permanent that trigger speaks of has left the battlefield already, so it
/// moves nothing (CR 400.7, 610.3b), and the new one's trigger does. A game
/// below rules revision 6 goes on as it was recorded, the old trigger asking
/// too.
#[test]
fn a_trigger_whose_source_left_and_came_back_takes_nothing() {
    for revision in [5, baylee_core::preset::RULES_REVISION] {
        let mut engine = holder_enters(revision, 7448);
        aim_holder(&mut engine, true);
        at_the_holder(&mut engine, 1);
        aim_holder(&mut engine, true);
        walk_until(&mut engine, |e| {
            matches!(e.pending(), Pending::ChooseCards { .. })
        });
        let held = the(&engine, ZoneLocation::Hand(them()), BODY);
        let body = the(&engine, ZoneLocation::Battlefield, BODY);
        assert_eq!(offered(&engine).0, vec![held, body]);
        choose(&mut engine, me(), vec![held]);
        walk_until(&mut engine, |e| {
            matches!(e.pending(), Pending::ChooseCards { .. }) || e.state().zones.stack_is_empty()
        });
        if revision < 6 {
            assert_eq!(offered(&engine).0, vec![body], "as older games went");
            continue;
        }
        settle(&mut engine, me());
        let zones =
            |engine: &Bench| [held, body].map(|id| engine.state().object(id).expect("a card").zone);
        assert_eq!(zones(&engine), [Zone::Exile, Zone::Battlefield]);
        release(&mut engine);
        assert_eq!(zones(&engine), [Zone::Hand, Zone::Battlefield]);
    }
}
