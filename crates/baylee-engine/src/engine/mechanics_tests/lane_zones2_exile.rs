//! Cards in exile as targets, and suspended ones (CR 702.62b): counters put
//! on and taken off, the last of them casting the card, and abilities that
//! work while their source is suspended.
use super::*;
use crate::object::Rider;
use crate::zone::{Zone, ZonePosition};
use baylee_cards_dsl::prelude::triggered as triggers;
use baylee_cards_dsl::{
    Amount, Condition, CounterKind, Filter, RemoveCounterCount, RemoveCounterSubject,
    ReplacementRule, TargetReq, TargetSpec, Trigger, TriggerZone, ZoneRef, ZoneSel,
};

const HASTEN: u32 = 8700;
const DELAY: u32 = 8701;
const MOMENTS: u32 = 8702;
const LONGER: u32 = 8703;
const DIFFUSE: u32 = 8704;
const DOUBLER: u32 = 8705;
const DREAM: u32 = 8706;
const RELIC: u32 = 8707;
const KRAKEN: u32 = 8708;
const TRINKET: u32 = 8709;
const MENDER: u32 = 8710;

const SUSPENDED: Filter = Filter::Suspended;
const EITHER: TargetSpec = TargetSpec::ObjectOrCardInExile(&Filter::Any, &SUSPENDED);

const fn off(subject: RemoveCounterSubject, n: u32) -> Effect {
    Effect::RemoveCounters {
        subject,
        kind: Some(CounterKind::Time),
        count: RemoveCounterCount::Exact(Amount::Fixed(n)),
    }
}

const fn each_suspended(then: &'static [Effect]) -> Effect {
    Effect::RepeatEachObject {
        zone: ZoneSel::ExileAll,
        filter: &SUSPENDED,
        only_found: false,
        then,
    }
}

const fn on_each(filter: &'static Filter) -> Effect {
    Effect::AddCounterFilter {
        filter,
        kind: CounterKind::Time,
        amount: Amount::Fixed(2),
    }
}

/// "Remove two time counters from target permanent or suspended card."
static HASTENING: &[Effect] = &[off(RemoveCounterSubject::Targets, 2)];
/// "Put two time counters on target permanent or suspended card."
static DELAYING: &[Effect] = &[Effect::AddCounter {
    kind: CounterKind::Time,
    amount: Amount::Fixed(2),
}];
/// "Remove two time counters from each permanent and each suspended card."
static QUICKENING: &[Effect] = &[
    off(RemoveCounterSubject::Filter(&Filter::Any), 2),
    each_suspended(&[off(RemoveCounterSubject::Event, 2)]),
];
/// "Put two time counters on each permanent with a time counter on it and
/// each suspended card."
static SLOWING: &[Effect] = &[
    on_each(&Filter::HasCounter(CounterKind::Time)),
    each_suspended(&[Effect::SuspendCard {
        target: TargetSpec::EventObject,
        counters: Amount::Fixed(2),
    }]),
];
/// "Return target permanent or suspended card to its owner's hand."
static DIFFUSING: &[Effect] = &[Effect::ReturnToHand { target: EITHER }];

const ONE: Option<TargetReq> = Some(TargetReq::one(EITHER));
static HASTEN_ABILITIES: &[AbilityDef] = &[free(HASTENING, ONE)];
static DELAY_ABILITIES: &[AbilityDef] = &[free(DELAYING, ONE)];
static MOMENTS_ABILITIES: &[AbilityDef] = &[free(QUICKENING, None)];
static LONGER_ABILITIES: &[AbilityDef] = &[free(SLOWING, None)];
static DIFFUSE_ABILITIES: &[AbilityDef] = &[free(DIFFUSING, ONE)];
static DOUBLER_ABILITIES: &[AbilityDef] = &[AbilityDef::Replacement(
    ReplacementRule::DoubleCounterPlacement {
        object_filter: &Filter::ControlledByYou,
    },
)];
/// "Whenever an opponent casts a spell, if this card is suspended, remove a
/// time counter from it."
static KRAKEN_ABILITIES: &[AbilityDef] = &[triggers!(
    Trigger::SpellCast(&Filter::ControlledByOpponent),
    &[Effect::RemoveCounterSelf {
        kind: CounterKind::Time,
        n: 1,
    }],
    zone = TriggerZone::Exile,
    condition = Some(Condition::SourceMatches(&Filter::And(&[
        Filter::InZone(ZoneRef::Exile),
        Filter::Suspended,
    ])))
)];

fn cards() -> Vec<&'static CardDef> {
    let make = |index, name, cost, types, abilities| {
        card(index, face(name, cost, types), KeywordSet::EMPTY, abilities)
    };
    let artifact = |index, name, abilities| make(index, name, "{0}", TypeSet::ARTIFACT, abilities);
    vec![
        artifact(HASTEN, "Hasten", HASTEN_ABILITIES),
        artifact(DELAY, "Delay", DELAY_ABILITIES),
        artifact(MOMENTS, "Moments", MOMENTS_ABILITIES),
        artifact(LONGER, "Longer", LONGER_ABILITIES),
        artifact(DIFFUSE, "Diffuse", DIFFUSE_ABILITIES),
        artifact(DOUBLER, "Doubler", DOUBLER_ABILITIES),
        make(DREAM, "Dream", "{7}", TypeSet::ARTIFACT, &[]),
        make(RELIC, "Relic", "{7}", TypeSet::ARTIFACT, &[]),
        make(KRAKEN, "Kraken", "{7}", TypeSet::ARTIFACT, KRAKEN_ABILITIES),
        artifact(TRINKET, "Trinket", &[]),
        artifact(MENDER, "Mender", &[]),
    ]
}

/// A game with `source` in play beside `also`, and these cards of the two
/// hands exiled.
fn table(source: u32, also: &[u32], mine: &[u32], theirs: &[u32]) -> (Bench, ObjectId) {
    let mut field = vec![source];
    field.extend_from_slice(also);
    let mut e = bench_now(
        u64::from(source),
        cards(),
        [
            Seat::with(&field).holding(mine),
            Seat::default().holding(theirs),
        ],
    );
    to_main(&mut e, me());
    for (owner, indexes) in [(me(), mine), (them(), theirs)] {
        for &index in indexes {
            let card = the(&e, ZoneLocation::Hand(owner), index);
            e.state
                .move_object(
                    card,
                    ZoneLocation::Exile(owner),
                    ZonePosition::Top,
                    crate::event::Cause::Effect,
                )
                .unwrap();
        }
    }
    let source = the(&e, ZoneLocation::Battlefield, source);
    (e, source)
}

fn exiled(e: &Bench, owner: PlayerId, index: u32) -> ObjectId {
    the(e, ZoneLocation::Exile(owner), index)
}

fn give_time(e: &mut Bench, id: ObjectId, n: u16, suspend: bool) {
    let object = e.state.object_mut(id).unwrap();
    object.counters.set(CounterKind::Time, n);
    if suspend {
        object.riders.push(Rider::Suspend);
    }
}

fn time(e: &Bench, id: ObjectId) -> u16 {
    e.state()
        .object(id)
        .unwrap()
        .counters
        .get(CounterKind::Time)
}

fn zone(e: &Bench, id: ObjectId) -> Zone {
    e.state().object(id).unwrap().zone
}

#[track_caller]
fn aim(e: &mut Bench, source: ObjectId, at: ObjectId) -> Vec<ObjectId> {
    activate(e, me(), source, 0);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("{:?}", e.pending())
    };
    e.apply(
        me(),
        PlayerAction::ChooseTargets {
            objects: vec![at],
            players: vec![],
        },
    )
    .unwrap();
    options
}

/// Suspended cards of both players are offered beside the permanents, a card
/// that only has the counters is not; and with the last counter gone its
/// owner may cast the card, whoever took it off.
#[test]
fn the_last_time_counter_taken_off_casts_the_card() {
    let (mut e, hasten) = table(HASTEN, &[], &[DREAM, RELIC], &[KRAKEN]);
    let dream = exiled(&e, me(), DREAM);
    let relic = exiled(&e, me(), RELIC);
    let kraken = exiled(&e, them(), KRAKEN);
    give_time(&mut e, dream, 2, true);
    give_time(&mut e, relic, 2, false);
    give_time(&mut e, kraken, 3, true);
    let options = aim(&mut e, hasten, dream);
    assert_eq!(options, [hasten, dream, kraken]);
    walk_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    assert_eq!((time(&e, dream), time(&e, kraken)), (0, 3));
    assert_eq!(e.pending().asked(), Some(me()));
    e.apply(me(), PlayerAction::YesNo(true)).unwrap();
    settle(&mut e, me());
    assert_eq!(zone(&e, dream), Zone::Battlefield);
}

/// A counter put on another player's suspended card, and none on one that
/// has left exile since.
#[test]
fn time_counters_are_put_on_a_suspended_card_that_is_still_there() {
    for gone in [false, true] {
        let (mut e, delay) = table(DELAY, &[], &[], &[DREAM]);
        let dream = exiled(&e, them(), DREAM);
        give_time(&mut e, dream, 1, true);
        aim(&mut e, delay, dream);
        if gone {
            e.state
                .move_object(
                    dream,
                    ZoneLocation::Graveyard(them()),
                    ZonePosition::Top,
                    crate::event::Cause::Effect,
                )
                .unwrap();
        }
        settle(&mut e, me());
        assert_eq!(time(&e, dream), if gone { 0 } else { 3 });
    }
}

/// Two from every one of them, less from who has less; and two on each.
#[test]
fn each_permanent_and_each_suspended_card() {
    let (mut e, moments) = table(MOMENTS, &[TRINKET, MENDER], &[DREAM, RELIC], &[KRAKEN]);
    let trinket = the(&e, ZoneLocation::Battlefield, TRINKET);
    let mender = the(&e, ZoneLocation::Battlefield, MENDER);
    let dream = exiled(&e, me(), DREAM);
    let relic = exiled(&e, me(), RELIC);
    let kraken = exiled(&e, them(), KRAKEN);
    let all = [trinket, mender, dream, relic, kraken];
    for (id, n) in all.into_iter().zip([1, 5, 4, 4, 3]) {
        give_time(&mut e, id, n, id != relic);
    }
    activate(&mut e, me(), moments, 0);
    settle(&mut e, me());
    assert_eq!(all.map(|id| time(&e, id)), [0, 3, 2, 4, 1]);

    let (mut e, longer) = table(LONGER, &[TRINKET, MENDER], &[DREAM, RELIC], &[KRAKEN]);
    for (id, n) in all.into_iter().zip([1, 0, 4, 4, 3]) {
        give_time(&mut e, id, n, id != relic);
    }
    activate(&mut e, me(), longer, 0);
    settle(&mut e, me());
    assert_eq!(all.map(|id| time(&e, id)), [3, 0, 6, 4, 5]);
}

/// Below revision 6 the two counters were shared out among the permanents.
#[test]
fn an_old_game_shares_the_number_out() {
    let (mut e, moments) = table(MOMENTS, &[TRINKET, MENDER], &[], &[]);
    e.state.rules_revision = 5;
    let trinket = the(&e, ZoneLocation::Battlefield, TRINKET);
    let mender = the(&e, ZoneLocation::Battlefield, MENDER);
    give_time(&mut e, trinket, 5, false);
    give_time(&mut e, mender, 5, false);
    activate(&mut e, me(), moments, 0);
    walk_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseNumber { .. })
    });
    e.apply(me(), PlayerAction::ChooseNumber(2)).unwrap();
    settle(&mut e, me());
    assert_eq!((time(&e, trinket), time(&e, mender)), (3, 5));
}

/// "A permanent you control" is not a card in exile (CR 110.1).
#[test]
fn what_doubles_counters_on_permanents_leaves_exile_alone() {
    let (mut e, delay) = table(DELAY, &[DOUBLER, TRINKET], &[DREAM], &[]);
    let trinket = the(&e, ZoneLocation::Battlefield, TRINKET);
    let dream = exiled(&e, me(), DREAM);
    give_time(&mut e, dream, 1, true);
    aim(&mut e, delay, dream);
    settle(&mut e, me());
    assert_eq!(time(&e, dream), 3);
    aim(&mut e, delay, trinket);
    settle(&mut e, me());
    assert_eq!(time(&e, trinket), 4);
}

/// It goes to its owner's hand and is no suspended card there or later.
#[test]
fn a_suspended_card_returns_to_its_owners_hand() {
    let (mut e, diffuse) = table(DIFFUSE, &[], &[], &[DREAM]);
    let dream = exiled(&e, them(), DREAM);
    give_time(&mut e, dream, 3, true);
    aim(&mut e, diffuse, dream);
    settle(&mut e, me());
    let card = e.state().object(dream).unwrap();
    assert_eq!((card.zone, card.zone_owner), (Zone::Hand, Some(them())));
    assert_eq!(time(&e, dream), 0);
    assert!(!card.riders.contains(&Rider::Suspend));
}

/// The ability works in exile while the card is suspended, and only then.
#[test]
fn an_ability_works_while_its_source_is_suspended() {
    for suspend in [true, false] {
        let mut e = bench_now(
            8708,
            cards(),
            [
                Seat::default().holding(&[KRAKEN]),
                Seat::default().holding(&[TRINKET]),
            ],
        );
        let kraken = the(&e, ZoneLocation::Hand(me()), KRAKEN);
        e.state
            .move_object(
                kraken,
                ZoneLocation::Exile(me()),
                ZonePosition::Top,
                crate::event::Cause::Effect,
            )
            .unwrap();
        give_time(&mut e, kraken, 9, suspend);
        to_main(&mut e, them());
        let before = time(&e, kraken);
        let trinket = the(&e, ZoneLocation::Hand(them()), TRINKET);
        e.apply(them(), PlayerAction::CastSpell { card: trinket })
            .unwrap();
        settle(&mut e, them());
        assert_eq!(zone(&e, trinket), Zone::Battlefield);
        assert_eq!(before - time(&e, kraken), u16::from(suspend));
    }
}
