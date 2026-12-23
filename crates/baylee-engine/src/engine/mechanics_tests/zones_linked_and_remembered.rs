//! What one instruction remembers and another one uses: the exiled card a
//! creature gained an ability about, cards that several players chose and that
//! move together, and permanents linked to the source that took them.

use super::*;
use crate::event::Cause;
use crate::zone::ZonePosition;
use baylee_cards_dsl::{
    Amount, ChooseMove, ChooseZone, Duration, Filter, MoveSubject, PlayCostMode, PlayCount,
    PlaySource, PlayerRel, TargetReq, TargetSpec, Trigger, ZoneRef, ZoneSel, spell, triggered,
};
use baylee_core::ids::Defender;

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
            first: &[Effect::exile(TargetSpec::CardInGraveyard(
                &CHEAP,
                PlayerRel::You
            ))],
            then: &[Effect::GrantAboutRemembered {
                target: TargetSpec::EventObject,
                ability: &COPIES_ITS_CARD,
            }],
        }],
        targets = Some(TargetReq::up_to_one(TargetSpec::CardInGraveyard(
            &CHEAP,
            PlayerRel::You
        )))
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

// ------------------------------------------------- moved together, and linked

const EACH_EXILES: u32 = 0;
const TAKE: u32 = 1;
const LINK: u32 = 2;
const BLINK: u32 = 3;
const DESTROY: u32 = 4;
const OTHER: TargetSpec = TargetSpec::Object(&Filter::Another);

fn driver() -> &'static CardDef {
    static DRIVE: &[AbilityDef] = &[
        // "Each opponent exiles a card from their graveyard."
        free(
            &[Effect::CaptureAffected {
                first: &[Effect::ForEachPlayer {
                    players: PlayerRel::EachOpponent,
                    effects: &[Effect::ChooseCard {
                        chooser: PlayerRel::EventPlayer,
                        zone: ChooseZone::Graveyard(PlayerRel::EventPlayer),
                        filter: &Filter::Any,
                        min: 1,
                        max: Amount::Fixed(1),
                        movement: ChooseMove::None,
                        then: &[],
                    }],
                }],
                then: &[
                    Effect::MoveRemembered(ChooseMove::ExileLinked),
                    Effect::GainLife {
                        amount: Amount::RememberedCount,
                    },
                ],
            }],
            None,
        ),
        // "Put a card exiled with this artifact into your hand."
        free(
            &[Effect::ChooseCard {
                chooser: PlayerRel::You,
                zone: ChooseZone::LinkedExile,
                filter: &Filter::Any,
                min: 1,
                max: Amount::Fixed(1),
                movement: ChooseMove::Hand,
                then: &[],
            }],
            None,
        ),
        free(
            &[Effect::LinkPermanent { target: OTHER }],
            Some(TargetReq::one(OTHER)),
        ),
        // "Exile the permanents linked with this artifact, then return them."
        free(
            &[Effect::MoveAndModify {
                subject: MoveSubject::AllInZone {
                    zone: ZoneSel::LinkedPermanents,
                    filter: &Filter::Any,
                },
                expected_origin: Some(ZoneRef::Battlefield),
                blink: true,
                owner_control: true,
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
        free(
            &[Effect::Destroy {
                target: OTHER,
                no_regen: false,
            }],
            Some(TargetReq::one(OTHER)),
        ),
    ];
    card(
        CARD,
        face("Driver", "{0}", TypeSet::ARTIFACT),
        KeywordSet::EMPTY,
        DRIVE,
    )
}

fn version(engine: &Bench, id: ObjectId) -> u32 {
    engine.state().object(id).expect("it exists").version
}

/// Both opponents choose, in turn order, before either card moves; both are
/// then exiled with the artifact, and "each card exiled this way" is two.
#[test]
fn cards_of_two_graveyards_leave_together() {
    let third = PlayerId::new(2);
    let holding = |card| Seat::default().holding(&[card]);
    let seats = [Seat::with(&[CARD]), holding(ONE), holding(TEN)];
    let mut engine = bench_now(9966, cards(driver()), seats);
    to_main(&mut engine, me());
    let source = the(&engine, ZoneLocation::Battlefield, CARD);
    let buried = [(them(), ONE), (third, TEN)].map(|(seat, card)| {
        let id = the(&engine, ZoneLocation::Hand(seat), card);
        put(&mut engine, id, ZoneLocation::Graveyard(seat));
        id
    });
    activate(&mut engine, me(), source, EACH_EXILES);
    for (seat, card) in [(them(), buried[0]), (third, buried[1])] {
        walk_until(&mut engine, |e| {
            matches!(e.pending(), Pending::ChooseCards { .. })
        });
        let Pending::ChooseCards {
            player, options, ..
        } = engine.pending().clone()
        else {
            unreachable!("walked to a choice");
        };
        assert_eq!((player, options), (seat, vec![card]));
        assert_eq!(buried.map(|id| zone_of(&engine, id)), [Zone::Graveyard; 2]);
        let objects = vec![card];
        engine
            .apply(seat, PlayerAction::ChooseObjects { objects })
            .expect("their own card");
    }
    settle(&mut engine, me());
    assert_eq!(buried.map(|id| zone_of(&engine, id)), [Zone::Exile; 2]);
    assert_eq!(life(&engine, me()), 22);
    activate(&mut engine, me(), source, TAKE);
    let mut with_it = choose(&mut engine, Some(buried[0]));
    with_it.sort_unstable();
    let mut both = buried.to_vec();
    both.sort_unstable();
    assert_eq!(with_it, both);
}

/// The permanents one artifact linked, each as the object it was then: not
/// what another artifact linked and not one that has left and come back. It
/// finds them whoever controls them, and after the artifact itself has gone.
#[test]
fn a_source_finds_the_permanents_linked_to_it() {
    let mut engine = start(
        9967,
        driver(),
        Seat::with(&[CARD, CARD, BEAR, RUNT]),
        Seat::with(&[BEAR, RUNT]),
    );
    let [first, second] = objects(&engine, ZoneLocation::Battlefield, CARD)[..] else {
        panic!("two artifacts are on the battlefield");
    };
    let [bear_a, bear_b] = objects(&engine, ZoneLocation::Battlefield, BEAR)[..] else {
        panic!("two Bears are on the battlefield");
    };
    let [runt_a, runt_b] = objects(&engine, ZoneLocation::Battlefield, RUNT)[..] else {
        panic!("two Runts are on the battlefield");
    };
    let all = [bear_a, bear_b, runt_a, runt_b];
    for (source, target) in [
        (first, bear_a),
        (first, bear_b),
        (first, runt_a),
        (second, runt_b),
    ] {
        activate(&mut engine, me(), source, LINK);
        aim(&mut engine, &[target]);
        settle(&mut engine, me());
    }
    let exile = ZoneLocation::Exile(me());
    put(&mut engine, runt_a, exile);
    put(&mut engine, runt_a, ZoneLocation::Battlefield);
    let before = all.map(|id| version(&engine, id));
    activate(&mut engine, me(), first, BLINK);
    activate(&mut engine, me(), second, DESTROY);
    aim(&mut engine, &[first]);
    settle(&mut engine, me());
    assert_eq!(zone_of(&engine, first), Zone::Graveyard);
    let moved = [0, 1, 2, 3].map(|n| version(&engine, all[n]) != before[n]);
    assert_eq!(moved, [true, true, false, false]);
    assert_eq!(all.map(|id| zone_of(&engine, id)), [Zone::Battlefield; 4]);
    activate(&mut engine, me(), second, BLINK);
    settle(&mut engine, me());
    assert_ne!(version(&engine, runt_b), before[3]);
}
