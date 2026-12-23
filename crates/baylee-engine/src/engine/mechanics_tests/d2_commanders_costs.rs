//! Commanders that go home and come out again, what was sacrificed for a cost
//! read by the ability, tokens of a chosen kind, fights in pairs, boards
//! shuffled away, a player a permanent keeps, and exile that ends with
//! another permanent (`Effect::ToCommandZone`, `RememberCost`,
//! `CreateTokenOfChosen`, `FightPairwise`, `ShuffleAllIntoLibrary`,
//! `ChoosePlayerForSource`, `ExileUntilOtherTargetLeaves`,
//! `LinkExiledToFound`), against made-up cards.
use super::*;
use baylee_cards_dsl::{
    Amount, CostPart, DefinedObjects, Duration, Filter, MoveSubject, PlayerRel, TargetSpec,
    TokenDef, Trigger, ZoneRef, ZoneSel, triggered,
};
use baylee_core::generated::subtypes::creature::GOBLIN;

const GENERAL: u32 = 99_541;
const BEAR: u32 = 99_542;
const THRONE: u32 = 99_543;
const ALTAR: u32 = 99_544;
const MINT: u32 = 99_545;
const PIT: u32 = 99_546;
const DAWN: u32 = 99_547;
const GRUDGE: u32 = 99_548;
const CELL: u32 = 99_549;
const URN: u32 = 99_550;

static HOUND: TokenDef = TokenDef {
    name: "Hound",
    types: TypeSet::CREATURE,
    power: Some(3),
    toughness: Some(3),
    ..TokenDef::DEFAULT
};

/// A token whose own ability speaks of the card exiled for it.
static WRAITH: TokenDef = TokenDef {
    name: "Wraith",
    types: TypeSet::CREATURE,
    power: Some(1),
    toughness: Some(1),
    abilities: &[triggered!(
        Trigger::LeavesBattlefield(&Filter::This),
        &[Effect::ReturnLinkedExile {
            to: ZoneRef::Graveyard
        }]
    )],
    ..TokenDef::DEFAULT
};

const ALL_HOME: DefinedObjects = DefinedObjects::AllInZone {
    zone: ZoneSel::Battlefield,
    filter: &Filter::IsCommander,
};

/// 0: every commander on the battlefield goes home; 1: every commander at
/// home enters under your control.
static THRONES: &[AbilityDef] = &[
    free(&[Effect::ToCommandZone { cards: ALL_HOME }], None),
    free(
        &[Effect::MoveAndModify {
            subject: MoveSubject::AllInZone {
                zone: ZoneSel::Command(PlayerRel::EachPlayer),
                filter: &Filter::IsCommander,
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
        None,
    ),
];

static COPY_WHAT_WAS_PAID: &[Effect] = &[Effect::RememberCost {
    then: &[Effect::ForEachRemembered {
        filter: &Filter::Any,
        effects: &[Effect::CreateTokenCopyOfDeparted {
            amount: Amount::Fixed(1),
            mods: &[],
        }],
    }],
}];

/// 0: a creature given up, and copied; 1: the same instruction behind a cost
/// that gave nothing up.
static ALTARS: &[AbilityDef] = &[
    paid(
        Cost {
            parts: &[CostPart::Sacrifice(&Filter::CREATURE)],
            ..Cost::FREE
        },
        COPY_WHAT_WAS_PAID,
        None,
    ),
    free(COPY_WHAT_WAS_PAID, None),
];

static MINTS: &[AbilityDef] = &[free(
    &[Effect::CreateTokenOfChosen {
        power: Amount::Fixed(4),
        toughness: Amount::Fixed(2),
    }],
    None,
)];

/// A Hound for each creature the opponents control, each against another.
static PITS: &[AbilityDef] = &[free(
    &[Effect::CaptureMatching {
        filter: &Filter::And(&[Filter::CREATURE, Filter::ControlledByOpponent]),
        then: &[
            Effect::CreateTokenN {
                token: &HOUND,
                amount: Amount::RememberedCount,
            },
            Effect::FightPairwise {
                fighters: DefinedObjects::Found,
                foes: DefinedObjects::Remembered,
            },
        ],
    }],
    None,
)];

/// 0: a Hound; 1: hands and permanents go, and as many cards come; 2: the
/// graveyards too, and nobody draws.
static DAWNS: &[AbilityDef] = &[
    free(&[Effect::CreateToken { token: &HOUND }], None),
    free(
        &[Effect::ShuffleAllIntoLibrary {
            who: PlayerRel::EachPlayer,
            graveyard: false,
            then_draw: true,
        }],
        None,
    ),
    free(
        &[Effect::ShuffleAllIntoLibrary {
            who: PlayerRel::EachPlayer,
            graveyard: true,
            then_draw: false,
        }],
        None,
    ),
];

/// 0: choose an opponent; 1: that player loses 2 life; and as it leaves,
/// that player loses 5 life.
static GRUDGES: &[AbilityDef] = &[
    free(
        &[Effect::ChoosePlayerForSource {
            who: PlayerRel::EachOpponent,
        }],
        None,
    ),
    free(
        &[Effect::LoseLife {
            amount: Amount::Fixed(2),
            target: PlayerRel::ChosenBySource,
        }],
        None,
    ),
    triggered!(
        Trigger::LeavesBattlefield(&Filter::This),
        &[Effect::LoseLife {
            amount: Amount::Fixed(5),
            target: PlayerRel::ChosenBySource,
        }]
    ),
];

static CELLS: &[AbilityDef] = &[AbilityDef::Activated {
    cost: Cost::FREE,
    effects: &[Effect::ExileUntilOtherTargetLeaves],
    targets: Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
    second_targets: Some(TargetReq::one(TargetSpec::Object(&Filter::HasType(
        TypeSet::ARTIFACT,
    )))),
    third_targets: None,
    timing: ActivationTiming::InstantSpeed,
    mana_ability: false,
    zone: ActivationZone::Battlefield,
    limit: ActivationLimit::Unlimited,
    x_value: baylee_cards_dsl::ActivationX::Any,
    cost_reduction: None,
}];

/// "Exile target creature and create a Wraith that brings it back."
static URNS: &[AbilityDef] = &[free(
    &[Effect::CaptureAffected {
        first: &[Effect::exile(TargetSpec::Object(&Filter::CREATURE))],
        then: &[
            Effect::CreateToken { token: &WRAITH },
            Effect::LinkExiledToFound,
        ],
    }],
    Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
)];

fn table<const N: usize>(seed: u64, seats: [Seat; N]) -> Bench {
    let artifact = |index, name, abilities| {
        let face = face(name, "{0}", TypeSet::ARTIFACT);
        card(index, face, KeywordSet::EMPTY, abilities)
    };
    let creature = |index, name, power, toughness| {
        let face = creature_face(name, "{0}", power, toughness);
        card(index, face, KeywordSet::EMPTY, &[])
    };
    let cards = vec![
        creature(GENERAL, "General", 4, 4),
        creature(BEAR, "Bear", 2, 2),
        artifact(THRONE, "Throne", THRONES),
        artifact(ALTAR, "Altar", ALTARS),
        artifact(MINT, "Mint", MINTS),
        artifact(PIT, "Pit", PITS),
        artifact(DAWN, "Dawn", DAWNS),
        artifact(GRUDGE, "Grudge", GRUDGES),
        artifact(CELL, "Cell", CELLS),
        artifact(URN, "Urn", URNS),
    ];
    let mut engine = bench_now(seed, cards, seats);
    to_main(&mut engine, me());
    engine
}

fn field(engine: &Bench, index: u32) -> ObjectId {
    the(engine, ZoneLocation::Battlefield, index)
}

/// Makes a card on the table the commander of `seat`.
fn command(engine: &mut Bench, seat: PlayerId, object: ObjectId) {
    engine.state.commanders[usize::from(seat.get())].push(crate::state::Commander {
        object,
        casts: 0,
        answered: 0,
    });
    engine.refresh_offer();
}

/// Uses ability `n` of `source` and resolves it, choosing `picks` whenever a
/// question offers one of them.
#[track_caller]
fn play(engine: &mut Bench, source: ObjectId, n: u32, picks: &[ObjectId]) {
    activate(engine, me(), source, n);
    for _ in 0..200 {
        let (player, action) = match engine.pending().clone() {
            Pending::Priority { player, .. } if engine.state().zones.stack_is_empty() => {
                assert_eq!(player, me());
                return;
            }
            Pending::Priority { player, .. } => (player, PlayerAction::PassPriority),
            Pending::ChooseCards {
                player, options, ..
            } => {
                let objects = picked(&options, picks);
                (player, PlayerAction::ChooseObjects { objects })
            }
            Pending::ChooseTargets {
                player, options, ..
            } => (
                player,
                PlayerAction::ChooseTargets {
                    objects: picked(&options, picks),
                    players: vec![],
                },
            ),
            other => panic!("unexpected question: {other:?}"),
        };
        engine.apply(player, action).expect("a legal answer");
    }
    panic!("never resolved");
}

fn picked(options: &[ObjectId], picks: &[ObjectId]) -> Vec<ObjectId> {
    picks
        .iter()
        .copied()
        .filter(|pick| options.contains(pick))
        .collect()
}

/// The tokens on the battlefield by name, with power, toughness, controller.
fn tokens(engine: &Bench) -> Vec<(String, i16, i16, PlayerId)> {
    let state = engine.state();
    let mut out: Vec<_> = state
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .filter_map(|&id| state.object(id))
        .filter(|object| object.card.is_none())
        .map(|object| {
            let chars = object.characteristics();
            (
                state.names.get(chars.name).to_string(),
                chars.power.unwrap_or(0),
                chars.toughness.unwrap_or(0),
                object.controller,
            )
        })
        .collect();
    out.sort();
    out
}

/// "Returns each commander … to the command zone" sends commanders alone, and
/// each to its owner, whoever controls it; "put all commanders from the
/// command zone onto the battlefield under your control" brings them all.
#[test]
fn commanders_go_to_their_owners_and_all_come_back_to_one_player() {
    let mut engine = table(
        541,
        [Seat::with(&[THRONE, GENERAL, BEAR]), Seat::with(&[GENERAL])],
    );
    let generals = objects(&engine, ZoneLocation::Battlefield, GENERAL);
    for &general in &generals {
        let owner = engine.state().object(general).unwrap().owner;
        command(&mut engine, owner, general);
    }
    let throne = field(&engine, THRONE);
    play(&mut engine, throne, 0, &[]);
    for seat in [me(), them()] {
        the(&engine, ZoneLocation::Command(seat), GENERAL);
    }
    field(&engine, BEAR);

    play(&mut engine, throne, 1, &[]);
    let back = objects(&engine, ZoneLocation::Battlefield, GENERAL);
    assert_eq!(back.len(), 2);
    for general in back {
        assert_eq!(engine.state().object(general).unwrap().controller, me());
    }
}

/// What was sacrificed is read as it last was (CR 608.2h), which the copy
/// shows; a cost that gave nothing up leaves nothing to do.
#[test]
fn what_was_sacrificed_for_the_cost_is_copied() {
    let mut engine = table(542, [Seat::with(&[ALTAR, BEAR, GENERAL]), Seat::default()]);
    let altar = field(&engine, ALTAR);
    play(&mut engine, altar, 1, &[]);
    assert_eq!(tokens(&engine), vec![]);

    let bear = field(&engine, BEAR);
    play(&mut engine, altar, 0, &[bear]);
    the(&engine, ZoneLocation::Graveyard(me()), BEAR);
    field(&engine, GENERAL);
    assert_eq!(tokens(&engine), vec![("Bear".to_string(), 2, 2, me())]);
}

/// The token has the color and the type chosen for the source, and the
/// type's name (CR 111.4); a source without a choice makes a plain one.
#[test]
fn a_token_takes_the_chosen_color_and_type() {
    let mut engine = table(543, [Seat::with(&[MINT]), Seat::default()]);
    let mint = field(&engine, MINT);
    {
        let source = engine.state.object_mut(mint).expect("the Mint");
        source.chosen_color = Some(baylee_core::mana::ManaColor::Red);
        source.chosen_subtype = Some(GOBLIN);
    }
    play(&mut engine, mint, 0, &[]);
    assert_eq!(tokens(&engine), vec![("Goblin".to_string(), 4, 2, me())]);
    let state = engine.state();
    let token = state
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .filter_map(|&id| state.object(id))
        .find(|object| object.card.is_none())
        .expect("the token");
    let chars = token.characteristics();
    assert!(chars.subtypes.contains(GOBLIN));
    assert_eq!(
        chars.colors,
        baylee_core::color::ColorSet::from_slice(&[baylee_core::color::Color::Red])
    );
}

/// Each token fights another creature, all at once: both Hounds live or die
/// by their own opponent alone (CR 701.14a).
#[test]
fn each_token_fights_a_different_creature() {
    let mut engine = table(544, [Seat::with(&[PIT]), Seat::with(&[BEAR, GENERAL])]);
    let pit = field(&engine, PIT);
    play(&mut engine, pit, 0, &[]);
    the(&engine, ZoneLocation::Graveyard(them()), BEAR);
    let general = field(&engine, GENERAL);
    assert_eq!(engine.state().object(general).unwrap().damage, 3);
    assert_eq!(tokens(&engine).len(), 1, "the General killed its Hound");
}

/// Everything goes at once, a token counts among the cards to draw, what
/// lies in a graveyard stays, and an opponent's permanent goes to its owner.
#[test]
fn hands_and_permanents_are_shuffled_away_and_counted() {
    let mut engine = table(
        545,
        [
            Seat::with(&[DAWN, BEAR]).holding(&[GENERAL]),
            Seat::with(&[BEAR]),
        ],
    );
    let dawn = field(&engine, DAWN);
    let mine = objects(&engine, ZoneLocation::Battlefield, BEAR)
        .into_iter()
        .find(|&id| engine.state().object(id).unwrap().owner == me())
        .expect("my Bear");
    move_to_graveyard(&mut engine, me(), mine);
    play(&mut engine, dawn, 0, &[]);
    let decks =
        [me(), them()].map(|seat| engine.state().zones.list(ZoneLocation::Library(seat)).len());
    play(&mut engine, dawn, 1, &[]);
    let hand = |seat| engine.state().zones.list(ZoneLocation::Hand(seat)).len();
    // The Dawn, the Hound and the General; and the other Bear.
    assert_eq!([hand(me()), hand(them())], [3, 1]);
    let after =
        [me(), them()].map(|seat| engine.state().zones.list(ZoneLocation::Library(seat)).len());
    // A token shuffled in is no card of the library.
    assert_eq!(after, [decks[0] - 1, decks[1]]);
    the(&engine, ZoneLocation::Graveyard(me()), BEAR);
}

/// With the graveyards, and nobody draws for it.
#[test]
fn the_graveyard_goes_too_when_it_is_named() {
    let mut engine = table(546, [Seat::with(&[DAWN, BEAR]), Seat::default()]);
    let dawn = field(&engine, DAWN);
    let bear = field(&engine, BEAR);
    move_to_graveyard(&mut engine, me(), bear);
    play(&mut engine, dawn, 2, &[]);
    for zone in [ZoneLocation::Graveyard(me()), ZoneLocation::Hand(me())] {
        assert!(engine.state().zones.list(zone).is_empty(), "{zone:?}");
    }
    assert_eq!(
        engine.state().object(bear).unwrap().zone,
        crate::zone::Zone::Library
    );
}

/// The player chosen by an ability is "that player" for the others, also for
/// the one that triggers as the permanent leaves. An opponent is asked for
/// among several, and one alone is not.
#[test]
fn a_permanent_keeps_the_player_chosen_for_it() {
    for seats in [2, 3] {
        let mut engine = if seats == 2 {
            table(547, [Seat::with(&[GRUDGE]), Seat::default()])
        } else {
            table(
                547,
                [Seat::with(&[GRUDGE]), Seat::default(), Seat::default()],
            )
        };
        let chosen = PlayerId::new(seats - 1);
        let grudge = field(&engine, GRUDGE);
        activate(&mut engine, me(), grudge, 0);
        if seats == 3 {
            walk_until(&mut engine, |e| {
                matches!(e.pending(), Pending::ChoosePlayer { .. })
            });
            engine
                .apply(me(), PlayerAction::ChoosePlayer(chosen))
                .expect("an opponent");
        }
        settle(&mut engine, me());
        let before = life(&engine, chosen);
        play(&mut engine, grudge, 1, &[]);
        assert_eq!(life(&engine, chosen), before - 2);
        move_to_graveyard(&mut engine, me(), grudge);
        engine
            .apply(me(), PlayerAction::PassPriority)
            .expect("a pass");
        settle(&mut engine, me());
        assert_eq!(life(&engine, chosen), before - 7);
        for other in 0..seats - 1 {
            let other = PlayerId::new(other);
            assert_eq!(life(&engine, other), before, "{other:?}");
        }
    }
}

/// "… until target [artifact] leaves the battlefield": the source may go, the
/// other target may not.
#[test]
fn exile_ends_as_the_other_target_leaves() {
    let mut engine = table(548, [Seat::with(&[CELL, MINT]), Seat::with(&[BEAR])]);
    let (cell, mint, bear) = (
        field(&engine, CELL),
        field(&engine, MINT),
        field(&engine, BEAR),
    );
    play(&mut engine, cell, 0, &[bear, mint]);
    the(&engine, ZoneLocation::Exile(them()), BEAR);
    move_to_graveyard(&mut engine, me(), cell);
    the(&engine, ZoneLocation::Exile(them()), BEAR);
    move_to_graveyard(&mut engine, me(), mint);
    let back = field(&engine, BEAR);
    assert_eq!(engine.state().object(back).unwrap().controller, them());
}

/// When the second target is gone by then, the first never moves
/// (CR 610.3a).
#[test]
fn nothing_is_exiled_once_the_other_target_has_left() {
    let mut engine = table(549, [Seat::with(&[CELL, MINT]), Seat::with(&[BEAR])]);
    let (cell, mint, bear) = (
        field(&engine, CELL),
        field(&engine, MINT),
        field(&engine, BEAR),
    );
    activate(&mut engine, me(), cell, 0);
    for object in [bear, mint] {
        let aim = PlayerAction::ChooseTargets {
            objects: vec![object],
            players: vec![],
        };
        engine.apply(me(), aim).expect("a target");
    }
    move_to_graveyard(&mut engine, me(), mint);
    settle(&mut engine, me());
    field(&engine, BEAR);
}

/// The token's own ability finds the card exiled for it, and no other.
#[test]
fn a_token_brings_back_the_card_exiled_for_it() {
    let mut engine = table(550, [Seat::with(&[URN]), Seat::with(&[BEAR, GENERAL])]);
    let (urn, bear, general) = (
        field(&engine, URN),
        field(&engine, BEAR),
        field(&engine, GENERAL),
    );
    let wraiths = |engine: &Bench| -> Vec<ObjectId> {
        let state = engine.state();
        state
            .zones
            .list(ZoneLocation::Battlefield)
            .iter()
            .copied()
            .filter(|&id| state.object(id).is_some_and(|o| o.card.is_none()))
            .collect()
    };
    play(&mut engine, urn, 0, &[bear]);
    let first = wraiths(&engine);
    play(&mut engine, urn, 0, &[general]);
    move_to_graveyard(&mut engine, me(), first[0]);
    engine
        .apply(me(), PlayerAction::PassPriority)
        .expect("a pass");
    settle(&mut engine, me());
    the(&engine, ZoneLocation::Graveyard(them()), BEAR);
    the(&engine, ZoneLocation::Exile(them()), GENERAL);
}
