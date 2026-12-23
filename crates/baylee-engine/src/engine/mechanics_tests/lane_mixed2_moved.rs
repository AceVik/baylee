//! What a later sentence says of the card an earlier one moved: a land that
//! has an ability until the card is cast, a creature that knows its exiled
//! card, copies of it, and the card that goes under the library when the turn
//! ends.

use super::*;
use crate::event::Cause;
use crate::zone::ZonePosition;
use baylee_cards_dsl::{
    ActivationZone, Amount, ChooseMove, ChooseZone, Condition, CounterKind, DelayedStep,
    DelayedTriggerWhen, Duration, Filter, Modifier, PlayCostMode, PlayCount, PlaySource, PlayerRel,
    ReflexiveWhen, TargetReq, TargetSpec, Trigger, TriggerRemember, activated, cost, spell,
    triggered,
};
use baylee_core::ids::Defender;
use baylee_core::mana::ManaColor;

const CARD: u32 = 9960;
const FIELD: u32 = 9961;
const BEAR: u32 = 9962;
const RUNT: u32 = 9963;
/// Instants that gain their caster 1 life and 10 life, for {1} and {3}.
const ONE: u32 = 9964;
const TEN: u32 = 9965;

const fn gain(life: u32) -> Effect {
    Effect::GainLife {
        amount: Amount::Fixed(life),
    }
}

/// The card under test and what the boards have beside it.
fn cards(card_under_test: &'static CardDef) -> Vec<&'static CardDef> {
    static ONE_ABILITIES: &[AbilityDef] = &[spell!(&[gain(1)])];
    static TEN_ABILITIES: &[AbilityDef] = &[spell!(&[gain(10)])];
    let instant = |index, name, cost, abilities| {
        card(
            index,
            face(name, cost, TypeSet::INSTANT),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    let body = |index, name, size| {
        card(
            index,
            creature_face(name, "{0}", size, size),
            KeywordSet::HASTE,
            &[],
        )
    };
    vec![
        card_under_test,
        card(
            FIELD,
            face("Field", "", TypeSet::LAND),
            KeywordSet::EMPTY,
            &[],
        ),
        body(BEAR, "Bear", 2),
        body(RUNT, "Runt", 1),
        instant(ONE, "One", "{1}", ONE_ABILITIES),
        instant(TEN, "Ten", "{3}", TEN_ABILITIES),
    ]
}

fn sorcery(abilities: &'static [AbilityDef]) -> &'static CardDef {
    card(
        CARD,
        face("Rite", "{0}", TypeSet::SORCERY),
        KeywordSet::EMPTY,
        abilities,
    )
}

fn start(seed: u64, card: &'static CardDef, mine: Seat, theirs: Seat) -> Bench {
    let mut engine = bench_now(seed, cards(card), [mine, theirs]);
    to_main(&mut engine, me());
    engine
}

fn put(engine: &mut Bench, id: ObjectId, zone: ZoneLocation) {
    engine
        .dev_state_mut(me())
        .expect("dev commands")
        .move_object(id, zone, ZonePosition::Top, Cause::Effect)
        .expect("it moves");
}

fn cast(engine: &mut Bench, seat: PlayerId, card: ObjectId) {
    engine
        .apply(seat, PlayerAction::CastSpell { card })
        .expect("the spell is offered");
}

fn aim(engine: &mut Bench, objects: &[ObjectId]) {
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: objects.to_vec(),
                players: Vec::new(),
            },
        )
        .expect("a legal target");
}

/// The other player as the target, however that is asked for.
fn aim_at_them(engine: &mut Bench) {
    let action = match engine.pending() {
        Pending::ChooseTargets { .. } => PlayerAction::ChooseTargets {
            objects: Vec::new(),
            players: vec![them()],
        },
        Pending::ChoosePlayer { .. } => PlayerAction::ChoosePlayer(them()),
        _ => return,
    };
    engine.apply(me(), action).expect("a legal target");
}

/// Walks to a choice among cards for me and answers it, `None` for no card.
/// Gives back what there was to choose from.
fn choose(engine: &mut Bench, pick: Option<ObjectId>) -> Vec<ObjectId> {
    walk_until(
        engine,
        |e| matches!(e.pending(), Pending::ChooseCards { player, .. } if *player == me()),
    );
    let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
        unreachable!("walked to a choice");
    };
    engine
        .apply(
            me(),
            PlayerAction::ChooseObjects {
                objects: pick.into_iter().collect(),
            },
        )
        .expect("a legal choice");
    options
}

fn zone_of(engine: &Bench, id: ObjectId) -> Zone {
    engine.state().object(id).expect("a card stays one").zone
}

fn attack(engine: &mut Bench, attackers: &[ObjectId]) {
    walk_until(
        engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == me()),
    );
    engine
        .apply(
            me(),
            PlayerAction::DeclareAttackers {
                attackers: attackers
                    .iter()
                    .map(|id| (*id, Defender::Player(them())))
                    .collect(),
            },
        )
        .expect("the attack is legal");
}

// ------------------------------------------- a creature and its exiled card

static CHEAP: Filter = Filter::And(&[Filter::INSTANT_OR_SORCERY, Filter::OwnedByYou]);
static COPIES_ITS_CARD: AbilityDef = triggered!(
    Trigger::DealsCombatDamageToPlayer(&Filter::This),
    &[Effect::Play {
        source: PlaySource::OfGrant,
        filter: &Filter::Any,
        controller: PlayerRel::You,
        count: PlayCount::One,
        cost: PlayCostMode::WithoutPayingManaCost,
        cast_only: true,
        copy: true,
        exile_instead_of_graveyard: false,
        optional: true,
    }]
);

/// "Whenever a creature you control enters, exile up to one target instant or
/// sorcery card from your graveyard. If a card is exiled this way, that
/// creature gains 'Whenever this creature deals combat damage to a player, copy
/// the exiled card. You may cast the copy without paying its mana cost.'"
fn magician() -> &'static CardDef {
    static TEACHES: &[AbilityDef] = &[triggered!(
        Trigger::EntersBattlefield(&Filter::YOUR_CREATURE),
        &[Effect::CaptureAffected {
            first: &[Effect::exile(TargetSpec::CardInGraveyard(&CHEAP, PlayerRel::You))],
            then: &[Effect::GrantAboutRemembered {
                target: TargetSpec::EventObject,
                ability: &COPIES_ITS_CARD,
            }],
        }],
        targets = Some(TargetReq::up_to_one(TargetSpec::CardInGraveyard(&CHEAP, PlayerRel::You)))
    )];
    card(
        CARD,
        face("Magician", "{0}", TypeSet::ENCHANTMENT),
        KeywordSet::EMPTY,
        TEACHES,
    )
}

/// My Bear learned Ten and my Runt learned One.
fn taught(seed: u64) -> (Bench, [ObjectId; 2], [ObjectId; 2]) {
    let mut engine = start(
        seed,
        magician(),
        Seat::with(&[CARD]).holding(&[BEAR, RUNT, ONE, TEN]),
        Seat::default(),
    );
    let mut creatures = Vec::new();
    let mut learned = Vec::new();
    for (creature, card) in [(BEAR, TEN), (RUNT, ONE)] {
        let card = the(&engine, ZoneLocation::Hand(me()), card);
        put(&mut engine, card, ZoneLocation::Graveyard(me()));
        let creature = the(&engine, ZoneLocation::Hand(me()), creature);
        cast(&mut engine, me(), creature);
        walk_until(&mut engine, |e| {
            matches!(e.pending(), Pending::ChooseTargets { .. })
        });
        aim(&mut engine, &[card]);
        settle(&mut engine, me());
        assert_eq!(zone_of(&engine, card), Zone::Exile);
        creatures.push(creature);
        learned.push(card);
    }
    (
        engine,
        [creatures[0], creatures[1]],
        [learned[0], learned[1]],
    )
}

/// Each knows its own card, casts a copy of it and leaves it where it is, turn
/// after turn.
#[test]
fn each_creature_copies_the_card_it_gained_its_ability_about() {
    let (mut engine, [bear, runt], [ten, one]) = taught(9962);
    for turn in 1..=2 {
        attack(&mut engine, &[bear, runt]);
        let mut offered = Vec::new();
        for _ in 0..2 {
            walk_until(
                &mut engine,
                |e| matches!(e.pending(), Pending::ChooseCards { player, .. } if *player == me()),
            );
            let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
                unreachable!("walked to it");
            };
            assert_eq!(options.len(), 1, "one card each: {options:?}");
            offered.push(options[0]);
            choose(&mut engine, Some(options[0]));
        }
        offered.sort_unstable();
        let mut both = vec![ten, one];
        both.sort_unstable();
        assert_eq!(offered, both);
        settle(&mut engine, me());
        assert_eq!(life(&engine, me()), 20 + 11 * turn);
        assert_eq!(zone_of(&engine, ten), Zone::Exile);
        if turn == 1 {
            to_main(&mut engine, them());
            to_main(&mut engine, me());
        }
    }
}

/// A card that is not in exile any more is not copied, one that comes back is
/// another card, and a creature that comes back is another creature.
#[test]
fn neither_a_card_nor_a_creature_that_comes_back_is_remembered() {
    let (mut engine, [bear, runt], [ten, one]) = taught(9963);
    put(&mut engine, ten, ZoneLocation::Graveyard(me()));
    put(&mut engine, ten, ZoneLocation::Exile(me()));
    put(&mut engine, runt, ZoneLocation::Hand(me()));
    to_main(&mut engine, them());
    to_main(&mut engine, me());
    cast(&mut engine, me(), runt);
    // Nothing is in my graveyard, so this time it learns nothing.
    settle(&mut engine, me());
    attack(&mut engine, &[bear, runt]);
    walk_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain && e.state().zones.stack_is_empty()
    });
    assert_eq!(life(&engine, them()), 17);
    assert_eq!(life(&engine, me()), 20, "nobody had a card to copy");
    assert_eq!(zone_of(&engine, one), Zone::Exile);
}

/// "Each player mills two cards. For each player, you may cast a card that
/// player milled this way without paying its mana cost."
#[test]
fn one_milled_card_of_each_player_is_cast() {
    static MILLS: &[AbilityDef] = &[spell!(&[Effect::CaptureAffected {
        first: &[Effect::Mill {
            target: PlayerRel::EachPlayer,
            amount: Amount::Fixed(2),
        }],
        then: &[Effect::ForEachPlayer {
            players: PlayerRel::EachPlayer,
            effects: &[Effect::Play {
                source: PlaySource::Remembered,
                filter: &Filter::OwnedBy(PlayerRel::EventPlayer),
                controller: PlayerRel::You,
                count: PlayCount::One,
                cost: PlayCostMode::WithoutPayingManaCost,
                cast_only: true,
                copy: false,
                exile_instead_of_graveyard: false,
                optional: true,
            }],
        }],
    }])];
    let mut engine = start(
        9970,
        sorcery(MILLS),
        Seat::default().holding(&[CARD, ONE, TEN]),
        Seat::default().holding(&[TEN, ONE, FIELD]),
    );
    let in_hand = |engine: &Bench, seat, index| the(engine, ZoneLocation::Hand(seat), index);
    let mine = [ONE, TEN].map(|index| in_hand(&engine, me(), index));
    let theirs = [TEN, FIELD].map(|index| in_hand(&engine, them(), index));
    // This one lies in their graveyard already and was not milled.
    let older = in_hand(&engine, them(), ONE);
    put(&mut engine, older, ZoneLocation::Graveyard(them()));
    for id in mine {
        put(&mut engine, id, ZoneLocation::Library(me()));
    }
    for id in theirs {
        put(&mut engine, id, ZoneLocation::Library(them()));
    }
    let rite = in_hand(&engine, me(), CARD);
    cast(&mut engine, me(), rite);
    let mut offered = choose(&mut engine, Some(mine[0]));
    offered.sort_unstable();
    let mut both = mine.to_vec();
    both.sort_unstable();
    assert_eq!(offered, both, "one of my two");
    assert_eq!(
        choose(&mut engine, Some(theirs[0])),
        [theirs[0]],
        "no land, and nothing that lay there before"
    );
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), 31);
    assert_eq!(zone_of(&engine, mine[1]), Zone::Graveyard);
    assert_eq!(zone_of(&engine, older), Zone::Graveyard);
}

// ------------------------------------------------ the next untap step

/// "Creatures target opponent controls don't untap during their next untap
/// step." Whatever they control then, and only then.
#[test]
fn a_player_skips_the_untapping_of_their_creatures_once() {
    static HOLDS: &[AbilityDef] = &[spell!(
        &[Effect::DontUntapNextUntap {
            who: PlayerRel::Chosen,
            filter: &Filter::YOUR_CREATURE,
        }],
        targets = Some(TargetReq::one(TargetSpec::AnyOpponent))
    )];
    let mut engine = start(
        9971,
        sorcery(HOLDS),
        Seat::with(&[BEAR]).holding(&[CARD]),
        Seat::with(&[BEAR, FIELD]).holding(&[RUNT]),
    );
    let rite = the(&engine, ZoneLocation::Hand(me()), CARD);
    cast(&mut engine, me(), rite);
    aim_at_them(&mut engine);
    settle(&mut engine, me());
    // One more comes under their control after the spell has resolved.
    let late = the(&engine, ZoneLocation::Hand(them()), RUNT);
    put(&mut engine, late, ZoneLocation::Battlefield);
    let bears = objects(&engine, ZoneLocation::Battlefield, BEAR);
    let (my_bear, their_bear): (Vec<ObjectId>, Vec<ObjectId>) = bears.into_iter().partition(|id| {
        engine
            .state()
            .object(*id)
            .is_some_and(|o| o.controller == me())
    });
    let field = the(&engine, ZoneLocation::Battlefield, FIELD);
    let all = [my_bear[0], their_bear[0], late, field];
    let tap = |engine: &mut Bench| {
        let state = engine.dev_state_mut(me()).expect("dev commands");
        for id in all {
            let object = state.object_mut(id).expect("on the battlefield");
            object.status.insert(crate::object::Status::TAPPED);
        }
    };
    let tapped = |engine: &Bench| {
        all.map(|id| {
            engine
                .state()
                .object(id)
                .is_some_and(|o| o.status.contains(crate::object::Status::TAPPED))
        })
    };
    tap(&mut engine);
    to_main(&mut engine, them());
    assert_eq!(
        tapped(&engine),
        [true, true, true, false],
        "both of theirs stay tapped, their land does not"
    );
    to_main(&mut engine, me());
    assert_eq!(tapped(&engine), [false, true, true, false]);
    to_main(&mut engine, them());
    assert_eq!(
        tapped(&engine),
        [false; 4],
        "the step after it is as always"
    );
}

/// "Tap target creature an opponent controls. That creature can't become
/// untapped for as long as you control" this: not by its controller's untap
/// step, not by a spell and not as a cost, and a stun counter stays, because
/// what can't happen is not replaced.
#[test]
fn a_creature_that_cant_become_untapped_stays_tapped_until_its_keeper_leaves() {
    const WINDER: u32 = 9966;
    static THEIRS: Filter = Filter::And(&[
        Filter::CREATURE,
        Filter::ControlledBy(PlayerRel::EachOpponent),
    ]);
    static KEEPER: &[AbilityDef] = &[triggered!(
        Trigger::EntersBattlefield(&Filter::This),
        &[
            Effect::TapTarget,
            Effect::ModifyTargets {
                modifier: Modifier::Rule(baylee_cards_dsl::StaticRule::CantBecomeUntapped),
                duration: Duration::WhileYouControlSource,
            },
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&THEIRS)))
    )];
    static WINDS: &[AbilityDef] = &[activated!(
        baylee_cards_dsl::Cost {
            mana: baylee_core::mana::ManaCost::ZERO,
            parts: &[baylee_cards_dsl::CostPart::UntapSelf],
        },
        &[gain(1)]
    )];
    static FREES: &[AbilityDef] = &[spell!(
        &[Effect::UntapTarget],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
    )];
    let mut defs = cards(card(
        CARD,
        creature_face("Keeper", "{0}", 1, 4),
        KeywordSet::EMPTY,
        KEEPER,
    ));
    defs.push(card(
        WINDER,
        creature_face("Winder", "{0}", 2, 2),
        KeywordSet::HASTE,
        WINDS,
    ));
    defs.push(card(
        9967,
        face("Loosen", "{0}", TypeSet::INSTANT),
        KeywordSet::EMPTY,
        FREES,
    ));
    let mut engine = bench_now(
        9973,
        defs,
        [
            Seat::with(&[]).holding(&[CARD, 9967, 9967]),
            Seat::with(&[WINDER]),
        ],
    );
    to_main(&mut engine, me());
    let winder = the(&engine, ZoneLocation::Battlefield, WINDER);
    let keeper = the(&engine, ZoneLocation::Hand(me()), CARD);
    let spells = objects(&engine, ZoneLocation::Hand(me()), 9967);
    let tapped = |engine: &Bench| {
        let object = engine.state().object(winder).expect("on the battlefield");
        (
            object.status.contains(crate::object::Status::TAPPED),
            object.counters.get(CounterKind::Stun),
        )
    };
    let winds = |engine: &mut Bench| {
        engine
            .apply(
                them(),
                PlayerAction::ActivateAbility {
                    source: winder,
                    ability_index: 0,
                },
            )
            .is_ok()
    };
    cast(&mut engine, me(), keeper);
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    aim(&mut engine, &[winder]);
    settle(&mut engine, me());
    assert_eq!(tapped(&engine), (true, 0));
    engine
        .dev_state_mut(me())
        .expect("dev commands")
        .object_mut(winder)
        .expect("on the battlefield")
        .counters
        .add(CounterKind::Stun, 1);
    cast(&mut engine, me(), spells[0]);
    aim(&mut engine, &[winder]);
    settle(&mut engine, me());
    assert_eq!(tapped(&engine), (true, 1), "a spell does not untap it");
    to_main(&mut engine, them());
    assert_eq!(tapped(&engine), (true, 1), "nor does its untap step");
    assert!(!winds(&mut engine), "and it is no cost anybody can pay");
    to_main(&mut engine, me());
    let keeper = the(&engine, ZoneLocation::Battlefield, CARD);
    put(&mut engine, keeper, ZoneLocation::Graveyard(me()));
    cast(&mut engine, me(), spells[1]);
    aim(&mut engine, &[winder]);
    settle(&mut engine, me());
    assert_eq!(tapped(&engine), (true, 0), "now the counter goes instead");
    to_main(&mut engine, them());
    assert_eq!(tapped(&engine), (false, 0), "and then it untaps as always");
}

// -------------------------------------------------- an emblem for another

/// "Target opponent gets an emblem with 'At the beginning of your upkeep, you
/// lose 5 life.'" (CR 114.2): that player owns it, and "you" is that player.
#[test]
fn an_emblem_belongs_to_the_player_who_gets_it() {
    static CURSES: &[AbilityDef] = &[spell!(
        &[Effect::CreateEmblemFor {
            who: PlayerRel::Chosen,
            abilities: &[triggered!(
                Trigger::StepBegin {
                    step: baylee_cards_dsl::StepKind::Upkeep,
                    whose: PlayerRel::You,
                },
                &[Effect::LoseLife {
                    target: PlayerRel::You,
                    amount: Amount::Fixed(5),
                }]
            )],
        }],
        targets = Some(TargetReq::one(TargetSpec::AnyOpponent))
    )];
    let mut engine = start(
        9972,
        sorcery(CURSES),
        Seat::default().holding(&[CARD]),
        Seat::default(),
    );
    let rite = the(&engine, ZoneLocation::Hand(me()), CARD);
    cast(&mut engine, me(), rite);
    aim_at_them(&mut engine);
    settle(&mut engine, me());
    let emblem = *engine
        .state()
        .zones
        .list(ZoneLocation::Command(them()))
        .first()
        .expect("in their command zone");
    let object = engine.state().object(emblem).expect("the emblem");
    assert_eq!((object.owner, object.controller), (them(), them()));
    to_main(&mut engine, them());
    assert_eq!((life(&engine, me()), life(&engine, them())), (20, 15));
    to_main(&mut engine, me());
    assert_eq!((life(&engine, me()), life(&engine, them())), (20, 15));
    to_main(&mut engine, them());
    assert_eq!((life(&engine, me()), life(&engine, them())), (20, 10));
}
