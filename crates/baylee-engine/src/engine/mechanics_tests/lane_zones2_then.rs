//! What is done with the cards a line has just exiled as a price, discarded,
//! sacrificed or revealed.
use super::*;
use crate::zone::{Zone, ZonePosition};
use baylee_cards_dsl::prelude::triggered as triggers;
use baylee_cards_dsl::{
    Amount, AmountCmp, CardPick, ChooseMove, ChooseZone, ChosenCount, Condition, CopyCleanup,
    CopyMod, Cost, CostPart, CounterKind, DefinedObjects, ExilePermission, Filter, PeekPickDest,
    PeekRestDest, PickFrom, PlayWindow, PlayerRel, TargetSpec, ThisWay, Trigger, ZoneSel,
};

const DOLLS: u32 = 8740;
const EMBER: u32 = 8741;
const SPIT: u32 = 8742;
const LICH: u32 = 8743;
const KINDLE: u32 = 8744;
const WHEEL: u32 = 8745;
const QUEEN: u32 = 8746;
const PLOUGH: u32 = 8747;
const BALANCE: u32 = 8748;
const DRAGON: u32 = 8749;
const BEAR: u32 = 8750;
const OGRE: u32 = 8751;
const ONE: u32 = 8752;
const TWO: u32 = 8753;
const THREE: u32 = 8754;
const FIELD: u32 = 8755;

/// "Create two tokens that are copies of the exiled card, except they're
/// 0/0."
static COPYING: &[Effect] = &[Effect::RepeatEachObject {
    zone: ZoneSel::ExiledForThis,
    filter: &Filter::Any,
    only_found: false,
    then: &[Effect::CreateTokenCopy {
        target: TargetSpec::EventObject,
        controller: PlayerRel::You,
        amount: Amount::Fixed(2),
        mods: &[CopyMod::SetPT(5, 5)],
        tapped: false,
        attacking: false,
        haste_until_eot: false,
        cleanup: CopyCleanup::None,
    }],
}];
static PLAY_THEM: &[Effect] = &[Effect::GrantRememberedExilePermission {
    filter: &Filter::Any,
    permission: ExilePermission::play(PlayWindow::ThisTurn),
}];
/// "Exile a creature card at random from your graveyard. You may play it this
/// turn."
static EMBERS: &[Effect] = &[Effect::CaptureAffected {
    first: &[Effect::ChooseCardConstrained {
        chooser: PlayerRel::You,
        zone: ChooseZone::Graveyard(PlayerRel::You),
        filter: &Filter::CREATURE,
        min: 1,
        max: Amount::Fixed(1),
        at_random: true,
        distinct_names: false,
        reveal_chosen: false,
        movement: ChooseMove::Exile,
        then: &[],
    }],
    then: PLAY_THEM,
}];
/// "You may sacrifice it. If you do, exile the top X cards of your library,
/// where X is the number of charge counters on it."
static SPITTING: &[Effect] = &[Effect::MayDo {
    effects: &[Effect::SacrificeSelfThen {
        then: &[Effect::CaptureAffected {
            first: &[Effect::ExileTop {
                who: PlayerRel::You,
                count: Amount::CountersOnSource(CounterKind::Charge),
            }],
            then: PLAY_THEM,
        }],
    }],
}];
/// "Sacrifice any number of artifacts. Return that many creature cards from
/// your graveyard to the battlefield."
static CONQUERING: &[Effect] = &[
    Effect::SacrificeAnyNumber {
        who: PlayerRel::You,
        filter: &Filter::ARTIFACT,
    },
    Effect::ChooseWith {
        by: PlayerRel::You,
        count: Some(ChosenCount::Of(Amount::ThisWay(ThisWay::SacrificedCount))),
        most: None,
        effect: &Effect::ChooseCardEx {
            chooser: PlayerRel::You,
            zone: ChooseZone::Graveyard(PlayerRel::You),
            filter: &Filter::CREATURE,
            min: 1,
            max: Amount::ThisWay(ThisWay::SacrificedCount),
            reveal_chosen: false,
            movement: ChooseMove::Battlefield { tapped: false },
            not_chosen_movement: ChooseMove::None,
            then: &[],
            for_unchosen: &[],
        },
    },
];
static KINDLING: &[Effect] = &[Effect::RepeatProcess {
    effects: &[Effect::CaptureAffected {
        first: &[Effect::DiscardRandom {
            who: PlayerRel::You,
            count: Amount::Fixed(1),
        }],
        then: &[Effect::DealDamageEach {
            amount: Amount::RememberedManaValue,
            filter: &Filter::CREATURE,
        }],
    }],
    max_times: None,
    pre_condition: None,
    post_condition: None,
    optional: true,
    optional_before_first: false,
    per_pass_this_way: true,
}];
static WHEELING: &[Effect] = &[
    Effect::DiscardHand {
        who: PlayerRel::EachPlayer,
    },
    Effect::ForEachPlayer {
        players: PlayerRel::EachPlayer,
        effects: &[Effect::DrawCardsFor {
            amount: Amount::ThisWayBy {
                what: ThisWay::Discarded,
                who: PlayerRel::EventPlayer,
            },
            who: PlayerRel::EventPlayer,
        }],
    },
];
static WORTH_ONE: Filter =
    Filter::And(&[Filter::ARTIFACT, Filter::CmcEqualsAmount(&Amount::Fixed(1))]);
static WORTH_TWO: Filter =
    Filter::And(&[Filter::ARTIFACT, Filter::CmcEqualsAmount(&Amount::Fixed(2))]);
const fn onto_the_battlefield(filter: &'static Filter) -> CardPick {
    CardPick {
        filter,
        to: ChooseMove::Battlefield { tapped: false },
    }
}
static REIGNING: &[Effect] = &[Effect::CaptureAffected {
    first: &[Effect::DiscardHand {
        who: PlayerRel::You,
    }],
    then: &[
        Effect::DrawCards {
            amount: Amount::RememberedCount,
        },
        Effect::PickEach {
            from: PickFrom::Zone(ChooseZone::Remembered),
            picks: &[
                onto_the_battlefield(&WORTH_ONE),
                onto_the_battlefield(&WORTH_TWO),
            ],
            rest: ChooseMove::None,
        },
    ],
}];
/// "You may discard any number of land cards. Draw that many cards."
static PLOUGHING: &[Effect] = &[Effect::CaptureAffected {
    first: &[Effect::ChooseCardEx {
        chooser: PlayerRel::You,
        zone: ChooseZone::Hand(PlayerRel::You),
        filter: &Filter::LAND,
        min: 0,
        max: Amount::HandSize(PlayerRel::You),
        reveal_chosen: false,
        movement: ChooseMove::None,
        not_chosen_movement: ChooseMove::None,
        then: &[Effect::DiscardDefined {
            cards: DefinedObjects::Found,
        }],
        for_unchosen: &[],
    }],
    then: &[Effect::DrawCards {
        amount: Amount::RememberedCount,
    }],
}];
static BALANCING: &[AbilityDef] = &[triggers!(
    Trigger::SpellCast(&Filter::ControlledByOpponent),
    &[Effect::CaptureAffected {
        first: &[Effect::PeekAndReveal {
            library: PlayerRel::You,
            count: Amount::Fixed(1),
            reveal_all: true,
            reveal_chosen: false,
            filter: &Filter::Any,
            min_pick: 0,
            max_pick: 0,
            picked: PeekPickDest::StayOnTop,
            rest: PeekRestDest::StayInOrder,
            if_picked: &[],
        }],
        then: &[Effect::IfCondition {
            condition: Condition::All(&[
                Condition::AmountAtLeast(Amount::RememberedCount, 1),
                Condition::AmountCompare {
                    left: &Amount::RememberedManaValue,
                    op: AmountCmp::Equal,
                    right: &Amount::EventManaValue,
                },
            ]),
            then: &[Effect::CounterEventSpellOrAbility],
            otherwise: &[],
        }],
    }]
)];
static OTHER_OF_YOURS: Filter = Filter::And(&[Filter::ControlledByYou, Filter::Another]);
static GUESSING: &[AbilityDef] = &[triggers!(
    Trigger::EntersBattlefield(&OTHER_OF_YOURS),
    &[Effect::PeekAndReveal {
        library: PlayerRel::You,
        count: Amount::Fixed(1),
        reveal_all: false,
        reveal_chosen: true,
        filter: &Filter::SharesCardTypeWithReference,
        min_pick: 0,
        max_pick: 1,
        picked: PeekPickDest::Hand,
        rest: PeekRestDest::StayInOrder,
        if_picked: &[],
    }]
)];

static DOLLS_ABILITIES: &[AbilityDef] = &[paid(
    Cost {
        parts: &[CostPart::ExileFromGraveyard(&Filter::CREATURE)],
        ..Cost::FREE
    },
    COPYING,
    None,
)];
static EMBER_ABILITIES: &[AbilityDef] = &[free(EMBERS, None)];
static SPIT_ABILITIES: &[AbilityDef] = &[free(SPITTING, None)];
static LICH_ABILITIES: &[AbilityDef] = &[free(CONQUERING, None)];
static KINDLE_ABILITIES: &[AbilityDef] = &[free(KINDLING, None)];
static WHEEL_ABILITIES: &[AbilityDef] = &[free(WHEELING, None)];
static QUEEN_ABILITIES: &[AbilityDef] = &[free(REIGNING, None)];
static PLOUGH_ABILITIES: &[AbilityDef] = &[free(PLOUGHING, None)];

fn cards() -> Vec<&'static CardDef> {
    let make = |index, name, cost, types, abilities| {
        card(index, face(name, cost, types), KeywordSet::EMPTY, abilities)
    };
    let sign = |index, name, abilities| make(index, name, "{0}", TypeSet::ENCHANTMENT, abilities);
    let relic = |index, name, cost| make(index, name, cost, TypeSet::ARTIFACT, &[]);
    let beast = |index, name, cost, size| {
        let face = creature_face(name, cost, size, size);
        card(index, face, KeywordSet::EMPTY, &[])
    };
    vec![
        sign(DOLLS, "Dolls", DOLLS_ABILITIES),
        sign(EMBER, "Ember", EMBER_ABILITIES),
        sign(SPIT, "Spit", SPIT_ABILITIES),
        sign(LICH, "Lich", LICH_ABILITIES),
        sign(KINDLE, "Kindle", KINDLE_ABILITIES),
        sign(WHEEL, "Wheel", WHEEL_ABILITIES),
        sign(QUEEN, "Queen", QUEEN_ABILITIES),
        sign(PLOUGH, "Plough", PLOUGH_ABILITIES),
        sign(BALANCE, "Balance", BALANCING),
        sign(DRAGON, "Dragon", GUESSING),
        beast(BEAR, "Bear", "{1}{G}", 2),
        beast(OGRE, "Ogre", "{2}{R}", 3),
        relic(ONE, "One", "{1}"),
        relic(TWO, "Two", "{2}"),
        relic(THREE, "Three", "{3}"),
        make(FIELD, "Field", "{0}", TypeSet::LAND, &[]),
    ]
}

/// A game in my main phase, the source in play beside `also` and `held` in my
/// hand.
fn table(source: u32, also: &[u32], held: &[u32]) -> (Bench, ObjectId) {
    let mut field = vec![source];
    field.extend_from_slice(also);
    let seats = [Seat::with(&field).holding(held), Seat::default()];
    let mut e = bench_now(u64::from(source), cards(), seats);
    to_main(&mut e, me());
    let source = the(&e, ZoneLocation::Battlefield, source);
    (e, source)
}

/// My held cards of that kind go to `place`.
fn put(e: &mut Bench, index: u32, place: ZoneLocation) -> Vec<ObjectId> {
    let ids = objects(e, ZoneLocation::Hand(me()), index);
    for &id in &ids {
        e.state
            .move_object(id, place, ZonePosition::Top, crate::event::Cause::Effect)
            .unwrap();
    }
    ids
}

fn zone(e: &Bench, id: ObjectId) -> Zone {
    e.state().object(id).unwrap().zone
}

fn choose(e: &mut Bench, objects: Vec<ObjectId>) {
    walk_until(e, |e| matches!(e.pending(), Pending::ChooseCards { .. }));
    e.apply(me(), PlayerAction::ChooseObjects { objects })
        .unwrap();
}

fn say(e: &mut Bench, yes: bool) {
    walk_until(e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    e.apply(me(), PlayerAction::YesNo(yes)).unwrap();
}

fn may_play(e: &Bench, card: ObjectId) -> bool {
    e.state()
        .play_permissions
        .iter()
        .any(|p| p.card == card && p.player == me())
}

/// The copy is of the card exiled for this activation and no other, also when
/// that card has left exile by then.
#[test]
fn the_card_exiled_as_the_price_is_copied() {
    for gone in [false, true] {
        let (mut e, dolls) = table(DOLLS, &[], &[BEAR, OGRE]);
        let bear = put(&mut e, BEAR, ZoneLocation::Graveyard(me()))[0];
        let ogre = put(&mut e, OGRE, ZoneLocation::Graveyard(me()))[0];
        // The offer was made before the cards lay there.
        let pass = |e: &mut Bench| to_main(e, them());
        pass(&mut e);
        to_main(&mut e, me());
        for exiled in [bear, ogre] {
            activate(&mut e, me(), dolls, 0);
            if let Pending::ChooseCards { .. } = e.pending() {
                choose(&mut e, vec![exiled]);
            }
            assert_eq!(zone(&e, exiled), Zone::Exile);
            if gone {
                e.state
                    .move_object(
                        exiled,
                        ZoneLocation::Hand(me()),
                        ZonePosition::Top,
                        crate::event::Cause::Effect,
                    )
                    .unwrap();
            }
            settle(&mut e, me());
        }
        for (index, name) in [(BEAR, "Bear"), (OGRE, "Ogre")] {
            let copies: Vec<ObjectId> = e
                .state()
                .zones
                .list(ZoneLocation::Battlefield)
                .iter()
                .copied()
                .filter(|&id| {
                    let shown = e.state().object(id).unwrap().characteristics();
                    e.state().names.get(shown.name) == name
                })
                .collect();
            assert_eq!(copies.len(), 2, "{gone} {index}");
            for id in copies {
                let copy = e.state().object(id).unwrap();
                assert_eq!(copy.characteristics().power, Some(5));
                assert!(!copy.is_card());
            }
        }
    }
}

#[test]
fn a_card_at_random_may_be_played() {
    let (mut e, ember) = table(EMBER, &[], &[BEAR, ONE]);
    let bear = put(&mut e, BEAR, ZoneLocation::Graveyard(me()))[0];
    let one = put(&mut e, ONE, ZoneLocation::Graveyard(me()))[0];
    activate(&mut e, me(), ember, 0);
    settle(&mut e, me());
    assert_eq!(
        (zone(&e, bear), zone(&e, one)),
        (Zone::Exile, Zone::Graveyard)
    );
    assert!(may_play(&e, bear));
    // Nothing more to exile is no question and no harm.
    activate(&mut e, me(), ember, 0);
    settle(&mut e, me());
    assert_eq!(zone(&e, one), Zone::Graveyard);
}

/// The counters are those it had as it was sacrificed (CR 608.2h).
#[test]
fn the_counters_of_what_was_sacrificed_are_counted() {
    for yes in [true, false] {
        let (mut e, spit) = table(SPIT, &[], &[BEAR, OGRE, ONE]);
        let mut top = Vec::new();
        for index in [ONE, OGRE, BEAR] {
            top.extend(put(&mut e, index, ZoneLocation::Library(me())));
        }
        let object = e.state.object_mut(spit).unwrap();
        object.counters.set(CounterKind::Charge, 2);
        activate(&mut e, me(), spit, 0);
        say(&mut e, yes);
        settle(&mut e, me());
        let exiled: Vec<bool> = top.iter().map(|&id| may_play(&e, id)).collect();
        assert_eq!(exiled, [false, yes, yes]);
        assert_eq!(zone(&e, top[0]), Zone::Library);
    }
}

#[test]
fn as_many_creatures_come_back_as_were_sacrificed() {
    let (mut e, lich) = table(LICH, &[ONE, TWO, THREE], &[BEAR, BEAR, OGRE]);
    let mut dead = put(&mut e, BEAR, ZoneLocation::Graveyard(me()));
    dead.extend(put(&mut e, OGRE, ZoneLocation::Graveyard(me())));
    let paid = [ONE, TWO].map(|index| the(&e, ZoneLocation::Battlefield, index));
    activate(&mut e, me(), lich, 0);
    choose(&mut e, paid.to_vec());
    walk_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        options, min, max, ..
    } = e.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!((options.len(), min, max), (3, 2, 2));
    choose(&mut e, vec![dead[0], dead[2]]);
    settle(&mut e, me());
    assert_eq!(zone(&e, dead[0]), Zone::Battlefield);
    assert_eq!(zone(&e, dead[1]), Zone::Graveyard);
    assert_eq!(zone(&e, dead[2]), Zone::Battlefield);
    // Nothing sacrificed brings nothing back.
    activate(&mut e, me(), lich, 0);
    choose(&mut e, Vec::new());
    settle(&mut e, me());
    assert_eq!(zone(&e, dead[1]), Zone::Graveyard);
}

#[test]
fn each_pass_burns_for_the_card_it_discarded() {
    let (mut e, kindle) = table(KINDLE, &[OGRE], &[ONE, ONE]);
    let ogre = the(&e, ZoneLocation::Battlefield, OGRE);
    let marked = |e: &Bench| e.state().object(ogre).unwrap().damage;
    activate(&mut e, me(), kindle, 0);
    walk_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    assert_eq!(marked(&e), 1);
    say(&mut e, true);
    walk_until(&mut e, |e| {
        matches!(
            e.pending(),
            Pending::YesNo { .. } | Pending::Priority { .. }
        )
    });
    assert_eq!(marked(&e), 2, "one more, and not both again");
}

/// The second player does not draw before the last one has discarded, and
/// each draws their own number.
#[test]
fn each_player_draws_as_many_as_they_discarded() {
    let seats = [
        Seat::with(&[WHEEL]).holding(&[ONE, TWO, THREE]),
        Seat::default().holding(&[BEAR]),
    ];
    let mut e = bench_now(u64::from(WHEEL), cards(), seats);
    to_main(&mut e, me());
    let held = |e: &Bench, who| e.state().zones.list(ZoneLocation::Hand(who)).len();
    let before = (held(&e, me()), held(&e, them()));
    let wheel = the(&e, ZoneLocation::Battlefield, WHEEL);
    activate(&mut e, me(), wheel, 0);
    settle(&mut e, me());
    assert_eq!((held(&e, me()), held(&e, them())), before);
    assert_eq!(
        e.state().zones.list(ZoneLocation::Graveyard(them())).len(),
        before.1
    );
}

/// Only the cards discarded this way are on offer, one for each value.
#[test]
fn discarded_cards_are_picked_by_their_mana_value() {
    let (mut e, queen) = table(QUEEN, &[], &[ONE, ONE, TWO, THREE]);
    let old = objects(&e, ZoneLocation::Hand(me()), ONE)[0];
    e.state
        .move_object(
            old,
            ZoneLocation::Graveyard(me()),
            ZonePosition::Top,
            crate::event::Cause::Effect,
        )
        .unwrap();
    let one = the(&e, ZoneLocation::Hand(me()), ONE);
    let two = the(&e, ZoneLocation::Hand(me()), TWO);
    let three = the(&e, ZoneLocation::Hand(me()), THREE);
    activate(&mut e, me(), queen, 0);
    for expected in [one, two] {
        walk_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseCards { .. })
        });
        let Pending::ChooseCards { options, .. } = e.pending().clone() else {
            unreachable!()
        };
        assert_eq!(options, [expected]);
        choose(&mut e, vec![expected]);
    }
    settle(&mut e, me());
    let at = [old, one, two, three].map(|id| zone(&e, id));
    assert_eq!(
        at,
        [
            Zone::Graveyard,
            Zone::Battlefield,
            Zone::Battlefield,
            Zone::Graveyard
        ]
    );
}

#[test]
fn chosen_lands_are_discarded_and_counted_once() {
    let (mut e, plough) = table(PLOUGH, &[], &[FIELD, FIELD, FIELD, ONE]);
    let fields = objects(&e, ZoneLocation::Hand(me()), FIELD);
    let size = |e: &Bench| e.state().zones.list(ZoneLocation::Hand(me())).len();
    let before = size(&e);
    activate(&mut e, me(), plough, 0);
    choose(&mut e, vec![fields[0], fields[2]]);
    settle(&mut e, me());
    assert_eq!(zone(&e, fields[0]), Zone::Graveyard);
    assert_eq!(zone(&e, fields[1]), Zone::Hand);
    assert_eq!(size(&e), before, "two gone and two drawn");
}

/// A spell of the same mana value is countered, another one resolves.
#[test]
fn a_spell_worth_as_much_as_the_top_card_is_countered() {
    for (top, countered) in [(FIELD, true), (ONE, false)] {
        let seats = [
            Seat::with(&[BALANCE]).holding(&[top]),
            Seat::default().holding(&[WHEEL]),
        ];
        let mut e = bench_now(u64::from(BALANCE), cards(), seats);
        to_main(&mut e, them());
        put(&mut e, top, ZoneLocation::Library(me()));
        let wheel = the(&e, ZoneLocation::Hand(them()), WHEEL);
        e.apply(them(), PlayerAction::CastSpell { card: wheel })
            .unwrap();
        settle(&mut e, them());
        let expected = if countered {
            Zone::Graveyard
        } else {
            Zone::Battlefield
        };
        assert_eq!(zone(&e, wheel), expected);
    }
}

/// The card is on offer only when it shares a type with what entered.
#[test]
fn the_top_card_is_taken_if_it_shares_a_type() {
    for (top, shares) in [(TWO, false), (WHEEL, true)] {
        let (mut e, _) = table(DRAGON, &[], &[top, QUEEN]);
        let above = put(&mut e, top, ZoneLocation::Library(me()))[0];
        let queen = the(&e, ZoneLocation::Hand(me()), QUEEN);
        e.apply(me(), PlayerAction::CastSpell { card: queen })
            .unwrap();
        walk_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseCards { .. })
                || zone(e, queen) == Zone::Battlefield && e.state().zones.stack_is_empty()
        });
        if shares {
            choose(&mut e, vec![above]);
        } else if let Pending::ChooseCards { options, .. } = e.pending().clone() {
            assert_eq!(options, []);
            choose(&mut e, Vec::new());
        }
        settle(&mut e, me());
        let expected = if shares { Zone::Hand } else { Zone::Library };
        assert_eq!(zone(&e, above), expected);
    }
}
