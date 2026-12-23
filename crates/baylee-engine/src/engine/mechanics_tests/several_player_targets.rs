//! Several players named by one requirement: "any number of target players",
//! "two target players" (CR 115.1, 601.2c, 608.2b). Every one of them does
//! what "each of them" says, and what is not theirs happens once.

use super::*;
use crate::choice::CastModeKind;
use crate::zone::ZoneLocation;
use baylee_cards_dsl::prelude::{loyalty, mode, spell, triggered};
use baylee_cards_dsl::{
    Amount, CounterKind, Filter, ModeCount, PlayerRel, TargetConstraint, TargetSpec, Trigger,
};

const SOURCE: u32 = 99_610;
const BODY: u32 = 99_611;
const RIG: u32 = 99_612;

const ANY_PLAYERS: Option<TargetReq> = Some(TargetReq::up_to(TargetSpec::AnyPlayer, 255));
const ANY_OPPONENTS: Option<TargetReq> = Some(TargetReq::up_to(TargetSpec::AnyOpponent, 255));
const TWO_PLAYERS: Option<TargetReq> = Some(TargetReq::exactly(TargetSpec::AnyPlayer, 2));

const THEY_DRAW_TWO: Effect = Effect::DrawCardsFor {
    amount: Amount::Fixed(2),
    who: PlayerRel::Chosen,
};

const fn seat(n: u8) -> PlayerId {
    PlayerId::new(n)
}

/// The players a target question offers and its bounds. It offers no object:
/// nothing here can be answered with one.
#[track_caller]
fn asked(engine: &Bench) -> (Vec<PlayerId>, u32, u32) {
    let Pending::ChooseTargets {
        options,
        player_options,
        min,
        max,
        ..
    } = engine.pending()
    else {
        panic!("expected a target question, got {:?}", engine.pending())
    };
    assert_eq!(options.as_slice(), &[], "players are all it names");
    (player_options.clone(), *min, *max)
}

#[track_caller]
fn name(engine: &mut Bench, players: &[PlayerId]) {
    let Pending::ChooseTargets { player, .. } = engine.pending().clone() else {
        panic!("expected a target question, got {:?}", engine.pending())
    };
    engine
        .apply(
            player,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: players.to_vec(),
            },
        )
        .expect("the answer is within what was asked");
}

fn body() -> &'static CardDef {
    card(
        BODY,
        creature_face("Named Body", "{1}", 1, 1),
        KeywordSet::EMPTY,
        &[],
    )
}

/// Copies a spell with new targets, or without.
fn rig() -> &'static CardDef {
    static ABILITIES: &[AbilityDef] = &[free(
        &[Effect::CopyTargetSpell { mods: &[] }],
        Some(TargetReq::one(TargetSpec::Spell(&Filter::Any))),
    )];
    card(
        RIG,
        face("Named Rig", "{0}", TypeSet::ARTIFACT),
        KeywordSet::EMPTY,
        ABILITIES,
    )
}

fn board<const N: usize>(seed: u64, source: &'static CardDef, seats: [Seat; N]) -> Bench {
    let mut engine = bench(seed, vec![source, body(), rig()], seats);
    to_main(&mut engine, me());
    engine
}

fn instant(abilities: &'static [AbilityDef]) -> &'static CardDef {
    card(
        SOURCE,
        face("Named Spell", "{0}", TypeSet::INSTANT),
        KeywordSet::EMPTY,
        abilities,
    )
}

fn relic(abilities: &'static [AbilityDef]) -> &'static CardDef {
    card(
        SOURCE,
        face("Named Source", "{0}", TypeSet::ARTIFACT),
        KeywordSet::EMPTY,
        abilities,
    )
}

fn cast(engine: &mut Bench) -> ObjectId {
    let held = the(engine, ZoneLocation::Hand(me()), SOURCE);
    engine
        .apply(me(), PlayerAction::CastSpell { card: held })
        .expect("the spell is offered");
    held
}

fn hands<const N: usize>(engine: &Bench) -> [usize; N] {
    std::array::from_fn(|n| {
        engine
            .state()
            .zones
            .list(ZoneLocation::Hand(seat(n as u8)))
            .len()
    })
}

fn lives<const N: usize>(engine: &Bench) -> [i32; N] {
    std::array::from_fn(|n| life(engine, seat(n as u8)))
}

/// "Any number of target opponents each discard their hands, then draw two
/// cards. Draw a card."
fn wheel() -> &'static CardDef {
    static ABILITIES: &[AbilityDef] = &[spell!(
        &[
            Effect::DiscardHand {
                who: PlayerRel::Chosen,
            },
            THEY_DRAW_TWO,
            Effect::draw(1),
        ],
        targets = ANY_OPPONENTS
    )];
    instant(ABILITIES)
}

fn wheel_board(seed: u64) -> Bench {
    board(
        seed,
        wheel(),
        [
            Seat::with(&[]).holding(&[SOURCE]),
            Seat::with(&[]).holding(&[BODY, BODY, BODY]),
            Seat::with(&[]).holding(&[BODY, BODY, BODY]),
            Seat::with(&[]).holding(&[BODY, BODY, BODY]),
        ],
    )
}

/// None, one and all of three opponents. With none named the spell has no
/// target to lose, so it resolves, and its last sentence is the caster's
/// (CR 608.2b, 608.2c).
#[test]
fn each_of_any_number_of_opponents_acts() {
    for named in [&[][..], &[2], &[1, 2, 3]] {
        let mut engine = wheel_board(7201);
        let mut expected = hands::<4>(&engine);
        cast(&mut engine);
        assert_eq!(
            asked(&engine),
            (vec![seat(1), seat(2), seat(3)], 0, 3),
            "the caster is no opponent"
        );
        name(
            &mut engine,
            &named.iter().map(|&n| seat(n)).collect::<Vec<_>>(),
        );
        settle(&mut engine, me());
        for &n in named {
            expected[usize::from(n)] = 2;
        }
        assert_eq!(hands(&engine), expected, "named {named:?}");
        for n in 1..4 {
            assert_eq!(
                objects(&engine, ZoneLocation::Graveyard(seat(n)), BODY).len(),
                if named.contains(&n) { 3 } else { 0 },
                "seat {n} of {named:?}"
            );
        }
    }
}

/// A target gone at resolution takes nothing and gives nothing, and the rest
/// goes on; with every target gone the spell does not resolve (CR 608.2b).
#[test]
fn a_named_player_who_left_is_skipped() {
    for gone in [&[1][..], &[1, 2]] {
        let mut engine = wheel_board(7202);
        let before = hands::<4>(&engine);
        cast(&mut engine);
        name(&mut engine, &[seat(1), seat(2)]);
        for &n in gone {
            engine
                .apply(seat(n), PlayerAction::Concede)
                .expect("a player may concede");
        }
        settle(&mut engine, me());
        let after = hands::<4>(&engine);
        assert_eq!(after[3], before[3], "never named");
        if gone.len() == 1 {
            assert_eq!(after[2], 2, "the target still there");
            assert_eq!(after[0], before[0], "one spell cast, one card drawn");
        } else {
            assert_eq!(after[0], before[0] - 1, "nothing is drawn");
        }
    }
}

/// "Any number of target players each lose 2 life and sacrifice a creature.
/// You gain 3 life": an activated ability whose own part happens once.
#[test]
fn what_is_not_theirs_happens_once() {
    static ABILITIES: &[AbilityDef] = &[free(
        &[
            Effect::LoseLife {
                amount: Amount::Fixed(2),
                target: PlayerRel::Chosen,
            },
            Effect::SacrificeFilter {
                who: PlayerRel::Chosen,
                filter: &Filter::CREATURE,
            },
            Effect::GainLife {
                amount: Amount::Fixed(3),
            },
        ],
        ANY_PLAYERS,
    )];
    let mut engine = board(
        7203,
        relic(ABILITIES),
        [
            Seat::with(&[SOURCE]).at(20),
            Seat::with(&[BODY]).at(20),
            Seat::with(&[BODY]).at(20),
        ],
    );
    let source = the(&engine, ZoneLocation::Battlefield, SOURCE);
    activate(&mut engine, me(), source, 0);
    assert_eq!(asked(&engine), (vec![seat(0), seat(1), seat(2)], 0, 3));
    name(&mut engine, &[seat(2), seat(1)]);
    // Each of them picks the creature, in turn order (CR 101.4).
    for player in [seat(1), seat(2)] {
        walk_until(&mut engine, |e| {
            matches!(e.pending(), Pending::ChooseCards { .. })
        });
        let Pending::ChooseCards {
            player: asked,
            options,
            ..
        } = engine.pending().clone()
        else {
            unreachable!("walked to it");
        };
        assert_eq!((asked, options.len()), (player, 1), "their own creature");
        engine
            .apply(player, PlayerAction::ChooseObjects { objects: options })
            .expect("a creature of theirs");
    }
    settle(&mut engine, me());
    assert_eq!(lives(&engine), [23, 18, 18]);
    assert_eq!(objects(&engine, ZoneLocation::Battlefield, BODY), vec![]);
}

/// "Two target players": both, and two different ones (CR 601.2c). Where
/// there are not enough, the spell cannot be cast.
#[test]
fn an_exact_number_of_players_is_two_different_ones() {
    static ABILITIES: &[AbilityDef] = &[spell!(&[THEY_DRAW_TWO], targets = TWO_PLAYERS)];
    static THREE: &[AbilityDef] = &[spell!(
        &[THEY_DRAW_TWO],
        targets = Some(TargetReq::exactly(TargetSpec::AnyOpponent, 3))
    )];
    let seats = || {
        [
            Seat::with(&[]).holding(&[SOURCE]),
            Seat::with(&[]),
            Seat::with(&[]),
        ]
    };
    let mut engine = board(7204, instant(ABILITIES), seats());
    let before = hands::<3>(&engine);
    cast(&mut engine);
    assert_eq!(asked(&engine), (vec![seat(0), seat(1), seat(2)], 2, 2));
    let asking = engine.snapshot_hash();
    for refused in [&[seat(1)][..], &[seat(1), seat(1)]] {
        assert!(
            engine
                .apply(
                    me(),
                    PlayerAction::ChooseTargets {
                        objects: vec![],
                        players: refused.to_vec(),
                    },
                )
                .is_err(),
            "{refused:?}"
        );
        assert_eq!(engine.snapshot_hash(), asking);
    }
    name(&mut engine, &[seat(0), seat(2)]);
    settle(&mut engine, me());
    assert_eq!(
        hands(&engine),
        [before[0] - 1 + 2, before[1], before[2] + 2]
    );

    let engine = board(7205, instant(THREE), seats());
    let held = the(&engine, ZoneLocation::Hand(me()), SOURCE);
    assert!(
        !offer(&engine).1.castable.contains(&held),
        "two opponents are not three"
    );
}

/// "[-1]: Any number of target players each draw two cards", and with none
/// named the loyalty is paid all the same.
#[test]
fn a_loyalty_ability_names_any_number() {
    static ABILITIES: &[AbilityDef] = &[loyalty!(-1, &[THEY_DRAW_TWO], targets = ANY_PLAYERS)];
    for named in [&[][..], &[seat(1)], &[seat(0), seat(1), seat(2)]] {
        let mut walker = face("Named Walker", "{0}", TypeSet::PLANESWALKER);
        walker.loyalty = Some(3);
        let mut engine = board(
            7206,
            card(SOURCE, walker, KeywordSet::EMPTY, ABILITIES),
            [Seat::with(&[SOURCE]), Seat::with(&[]), Seat::with(&[])],
        );
        let before = hands::<3>(&engine);
        let walker = the(&engine, ZoneLocation::Battlefield, SOURCE);
        activate(&mut engine, me(), walker, 0);
        assert_eq!(asked(&engine), (vec![seat(0), seat(1), seat(2)], 0, 3));
        name(&mut engine, named);
        settle(&mut engine, me());
        let expected: [usize; 3] =
            std::array::from_fn(|n| before[n] + if named.contains(&seat(n as u8)) { 2 } else { 0 });
        assert_eq!(hands(&engine), expected, "{named:?}");
        assert_eq!(
            engine
                .state()
                .object(walker)
                .map(|o| o.counters.get(CounterKind::Loyalty)),
            Some(2)
        );
    }
}

/// "When this enters, any number of target players each lose 1 life. Put a
/// charge counter on this": "this" is the source whoever was named, and
/// also when nobody was.
#[test]
fn a_trigger_names_any_number_and_keeps_its_source() {
    static ABILITIES: &[AbilityDef] = &[triggered!(
        Trigger::ETB,
        &[
            Effect::LoseLife {
                amount: Amount::Fixed(1),
                target: PlayerRel::Chosen,
            },
            Effect::AddCounter {
                kind: CounterKind::Charge,
                amount: Amount::Fixed(1),
            },
        ],
        targets = ANY_PLAYERS
    )];
    for (named, lives_after) in [
        (&[][..], [20, 20, 20]),
        (&[seat(1)], [20, 19, 20]),
        (&[seat(1), seat(2)], [20, 19, 19]),
    ] {
        let mut engine = board(
            7207,
            relic(ABILITIES),
            [
                Seat::with(&[]).holding(&[SOURCE]).at(20),
                Seat::with(&[]).at(20),
                Seat::with(&[]).at(20),
            ],
        );
        let source = cast(&mut engine);
        walk_until(&mut engine, |e| {
            matches!(e.pending(), Pending::ChooseTargets { .. })
        });
        assert_eq!(asked(&engine), (vec![seat(0), seat(1), seat(2)], 0, 3));
        name(&mut engine, named);
        settle(&mut engine, me());
        assert_eq!(lives(&engine), lives_after);
        assert_eq!(
            engine
                .state()
                .object(source)
                .map(|o| o.counters.get(CounterKind::Charge)),
            Some(1),
            "{named:?}"
        );
    }
}

/// A mode that names several players, alone and beside another mode that
/// names a creature (CR 700.2c): each mode acts on its own targets.
#[test]
fn a_mode_names_several_players() {
    const CREATURE: TargetSpec = TargetSpec::Object(&Filter::CREATURE);
    static MODES: &[baylee_cards_dsl::SpellMode] = &[
        mode!(
            &[Effect::destroy(CREATURE)],
            targets = Some(TargetReq::one(CREATURE))
        ),
        mode!(
            &[Effect::LoseLife {
                amount: Amount::Fixed(4),
                target: PlayerRel::Chosen,
            }],
            targets = ANY_PLAYERS
        ),
    ];
    static ONE: &[AbilityDef] = &[AbilityDef::ModalSpell {
        choose: ModeCount::ONE,
        modes: MODES,
    }];
    static BOTH: &[AbilityDef] = &[AbilityDef::ModalSpell {
        choose: ModeCount::TWO,
        modes: MODES,
    }];
    for (abilities, both) in [(ONE, false), (BOTH, true)] {
        let mut engine = board(
            7208,
            instant(abilities),
            [
                Seat::with(&[]).holding(&[SOURCE]).at(20),
                Seat::with(&[BODY]).at(20),
                Seat::with(&[]).at(20),
            ],
        );
        cast(&mut engine);
        if let Pending::ChooseCastMode { options, .. } = engine.pending() {
            let pick = options
                .iter()
                .position(|option| {
                    option.kind
                        == if both {
                            CastModeKind::Modes(0b11)
                        } else {
                            CastModeKind::Mode(1)
                        }
                })
                .expect("the mode is offered");
            engine
                .apply(me(), PlayerAction::ChooseMode(pick))
                .expect("an offered mode");
        }
        if both {
            let target = the(&engine, ZoneLocation::Battlefield, BODY);
            engine
                .apply(
                    me(),
                    PlayerAction::ChooseTargets {
                        objects: vec![target],
                        players: vec![],
                    },
                )
                .expect("the first mode's creature");
        }
        assert_eq!(asked(&engine), (vec![seat(0), seat(1), seat(2)], 0, 3));
        name(&mut engine, &[seat(1), seat(2)]);
        settle(&mut engine, me());
        assert_eq!(lives(&engine), [20, 16, 16], "both modes: {both}");
        assert_eq!(
            objects(&engine, ZoneLocation::Battlefield, BODY).is_empty(),
            both
        );
    }
}

/// Each mode answers "those players" for itself, whichever of its neighbours
/// takes several targets that are no players, and wherever it stands.
#[test]
fn a_mode_of_several_players_beside_modes_of_several_permanents() {
    const CREATURES: TargetSpec = TargetSpec::Object(&Filter::CREATURE);
    const FEW: Option<TargetReq> = Some(TargetReq::up_to(CREATURES, 2));
    const DESTROY: &[Effect] = &[Effect::destroy(CREATURES)];
    const LOSE: &[Effect] = &[Effect::LoseLife {
        amount: Amount::Fixed(4),
        target: PlayerRel::Chosen,
    }];
    static FIRST: &[baylee_cards_dsl::SpellMode] = &[
        mode!(LOSE, targets = ANY_PLAYERS),
        mode!(DESTROY, targets = FEW),
    ];
    static LAST: &[baylee_cards_dsl::SpellMode] = &[
        mode!(DESTROY, targets = FEW),
        mode!(LOSE, targets = ANY_PLAYERS),
    ];
    static MIDDLE: &[baylee_cards_dsl::SpellMode] = &[
        mode!(DESTROY, targets = FEW),
        mode!(LOSE, targets = ANY_PLAYERS),
        mode!(DESTROY, targets = FEW),
    ];
    static ABILITIES: [&[AbilityDef]; 3] = [
        &[AbilityDef::ModalSpell {
            choose: ModeCount::TWO,
            modes: FIRST,
        }],
        &[AbilityDef::ModalSpell {
            choose: ModeCount::TWO,
            modes: LAST,
        }],
        &[AbilityDef::ModalSpell {
            choose: ModeCount::THREE,
            modes: MIDDLE,
        }],
    ];
    for (n, abilities) in ABILITIES.into_iter().enumerate() {
        let mut engine = board(
            7220,
            instant(abilities),
            [
                Seat::with(&[]).holding(&[SOURCE]).at(20),
                Seat::with(&[BODY, BODY, BODY, BODY]).at(20),
                Seat::with(&[]).at(20),
            ],
        );
        cast(&mut engine);
        let mut bodies = objects(&engine, ZoneLocation::Battlefield, BODY);
        while !matches!(engine.pending(), Pending::Priority { .. }) {
            match engine.pending().clone() {
                Pending::ChooseCastMode { options, .. } => {
                    let all = options
                        .iter()
                        .position(|option| {
                            matches!(option.kind, CastModeKind::Modes(set)
                                if set.count_ones() as usize == if n == 2 { 3 } else { 2 })
                        })
                        .expect("every mode together");
                    engine
                        .apply(me(), PlayerAction::ChooseMode(all))
                        .expect("an offered mode");
                }
                Pending::ChooseTargets { options, .. } if options.is_empty() => {
                    name(&mut engine, &[seat(1), seat(2)]);
                }
                Pending::ChooseTargets { .. } => {
                    engine
                        .apply(
                            me(),
                            PlayerAction::ChooseTargets {
                                objects: bodies.split_off(bodies.len() - 2),
                                players: vec![],
                            },
                        )
                        .expect("two creatures");
                }
                other => panic!("board {n}: {other:?}"),
            }
        }
        settle(&mut engine, me());
        assert_eq!(lives(&engine), [20, 16, 16], "board {n}");
        assert_eq!(
            objects(&engine, ZoneLocation::Battlefield, BODY).len(),
            bodies.len(),
            "board {n}"
        );
    }
}

/// A copy has the players the spell has, and each of them may be changed for
/// one who is not already named (CR 707.10c, 115.7d).
#[test]
fn a_copy_changes_one_of_several_players() {
    static ABILITIES: &[AbilityDef] = &[spell!(&[THEY_DRAW_TWO], targets = TWO_PLAYERS)];
    let mut engine = board(
        7209,
        instant(ABILITIES),
        [
            Seat::with(&[RIG]).holding(&[SOURCE]),
            Seat::with(&[]),
            Seat::with(&[]),
        ],
    );
    let before = hands::<3>(&engine);
    let rig = the(&engine, ZoneLocation::Battlefield, RIG);
    let spell = cast(&mut engine);
    name(&mut engine, &[seat(0), seat(1)]);
    activate(&mut engine, me(), rig, 0);
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![spell],
                players: vec![],
            },
        )
        .expect("the spell is a target");
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let mut slots = Vec::new();
    while let Pending::ChooseTargets {
        reason: crate::choice::TargetPrompt::Retarget { index, of, .. },
        player_options,
        max: 1,
        ..
    } = engine.pending().clone()
    {
        slots.push((index, of, player_options.clone()));
        // The first keeps its player; the second goes to the third seat.
        let change: &[PlayerId] = if index == 0 { &[] } else { &[seat(2)] };
        name(&mut engine, change);
    }
    assert_eq!(
        slots,
        vec![(0, 2, vec![seat(1), seat(2)]), (1, 2, vec![seat(2)])],
        "the first may still swap with the second; once it stays, only the \
         third seat is left for the second"
    );
    settle(&mut engine, me());
    assert_eq!(
        hands(&engine),
        [before[0] - 1 + 4, before[1] + 2, before[2] + 2],
        "the copy: seats 0 and 2, the spell: seats 0 and 1"
    );
}

/// "Choose two target players. Each of them …": a loop over the targets, in
/// turn order from the active player (CR 101.4).
#[test]
fn a_loop_visits_every_named_player() {
    static ABILITIES: &[AbilityDef] = &[spell!(
        &[Effect::ForEachPlayer {
            players: PlayerRel::Chosen,
            effects: &[Effect::SearchLibraryOf {
                library: PlayerRel::EventPlayer,
                owner_searches: true,
                filter: &Filter::Any,
                mana_value: None,
                finds: &[baylee_cards_dsl::effect::Find::HAND],
                optional: false,
            }],
        }],
        targets = TWO_PLAYERS
    )];
    let mut engine = board(
        7210,
        instant(ABILITIES),
        [
            Seat::with(&[]).holding(&[SOURCE]),
            Seat::with(&[]),
            Seat::with(&[]),
        ],
    );
    let before = hands::<3>(&engine);
    cast(&mut engine);
    name(&mut engine, &[seat(2), seat(0)]);
    let mut searched = Vec::new();
    for _ in 0..2 {
        walk_until(&mut engine, |e| {
            matches!(e.pending(), Pending::ChooseCards { .. })
        });
        let Pending::ChooseCards {
            player, options, ..
        } = engine.pending().clone()
        else {
            unreachable!("walked to a search")
        };
        searched.push(player);
        engine
            .apply(
                player,
                PlayerAction::ChooseObjects {
                    objects: options[..1].to_vec(),
                },
            )
            .expect("a card of the library");
    }
    settle(&mut engine, me());
    assert_eq!(searched, vec![seat(0), seat(2)]);
    assert_eq!(hands(&engine), [before[0], before[1], before[2] + 1]);
}

/// "Target player" stays the question about one player it always was, and
/// "up to one target player" can be answered with nobody.
#[test]
fn one_target_player_is_still_asked_for_as_one() {
    static ONE: &[AbilityDef] = &[spell!(
        &[THEY_DRAW_TWO],
        targets = Some(TargetReq::one(TargetSpec::AnyPlayer))
    )];
    static UP_TO_ONE: &[AbilityDef] = &[spell!(
        &[THEY_DRAW_TWO, Effect::draw(1)],
        targets = Some(TargetReq::up_to_one(TargetSpec::AnyPlayer))
    )];
    let seats = || [Seat::with(&[]).holding(&[SOURCE]), Seat::with(&[])];
    let mut engine = board(7211, instant(ONE), seats());
    cast(&mut engine);
    assert!(
        matches!(engine.pending(), Pending::ChoosePlayer { options, .. } if options.len() == 2)
    );

    let mut engine = board(7212, instant(UP_TO_ONE), seats());
    let before = hands::<2>(&engine);
    cast(&mut engine);
    assert_eq!(asked(&engine), (vec![seat(0), seat(1)], 0, 1));
    name(&mut engine, &[]);
    settle(&mut engine, me());
    assert_eq!(hands(&engine), before, "the caster drew for the spell");
}

/// Players named by two requirements are two different people, and no "each
/// of them": the text says which one it means, and an instruction over both
/// groups that asks for "that player" has no answer. That is how a card with
/// two target players has always played.
#[test]
fn two_requirements_are_not_one_group() {
    const OTHER: Option<TargetReq> = Some(
        TargetReq::one(TargetSpec::AnyPlayer)
            .with_constraint(TargetConstraint::DistinctFromPriorTargetGroups),
    );
    static ABILITIES: &[AbilityDef] = &[spell!(
        &[
            THEY_DRAW_TWO,
            Effect::WithSecondTarget(&[Effect::LoseLife {
                amount: Amount::Fixed(3),
                target: PlayerRel::Chosen,
            }]),
            Effect::WithAllTargets(&[Effect::LoseLife {
                amount: Amount::Fixed(7),
                target: PlayerRel::Chosen,
            }]),
        ],
        targets = Some(TargetReq::one(TargetSpec::AnyPlayer)),
        second_targets = OTHER
    )];
    let mut engine = board(
        7213,
        instant(ABILITIES),
        [
            Seat::with(&[]).holding(&[SOURCE]).at(20),
            Seat::with(&[]).at(20),
        ],
    );
    let before = hands::<2>(&engine);
    cast(&mut engine);
    engine
        .apply(me(), PlayerAction::ChoosePlayer(seat(0)))
        .expect("the first player");
    name(&mut engine, &[seat(1)]);
    settle(&mut engine, me());
    assert_eq!(hands(&engine), [before[0] - 1 + 2, before[1]]);
    assert_eq!(lives(&engine), [20, 17]);
}
