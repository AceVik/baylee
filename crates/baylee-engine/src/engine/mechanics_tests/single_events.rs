//! Triggers that hear one kind of event: a permanent explores, each single
//! counter, a spell is copied, a library is shuffled, something enters from a
//! graveyard.

use super::*;
use baylee_cards_dsl::{
    Amount, CounterKind, Filter, KeywordAction, PlayerRel, TargetSpec, Trigger, ZoneRef, activated,
    cost, triggered,
};

const EARS: u32 = 99_800;
const DOER: u32 = 99_801;
const IDOL: u32 = 99_802;
const BEAR: u32 = 99_803;
const CHANT: u32 = 99_804;

const fn gains(n: u32) -> Effect {
    Effect::GainLife {
        amount: Amount::Fixed(n),
    }
}

const fn explores(action: KeywordAction) -> Trigger {
    Trigger::Performs {
        action,
        who: PlayerRel::EachPlayer,
        filter: &Filter::YOUR_CREATURE,
    }
}

static BEAR_CARDS: Filter = Filter::And(&[Filter::CREATURE, Filter::OwnedByYou]);

static HEARS: &[AbilityDef] = &[
    triggered!(explores(KeywordAction::Explore), &[gains(1)]),
    triggered!(explores(KeywordAction::ExploreLand), &[gains(10)]),
    triggered!(explores(KeywordAction::ExploreNonland), &[gains(100)]),
    triggered!(
        Trigger::EachCounterPut {
            filter: &Filter::YOUR_CREATURE,
            kind: Some(CounterKind::Charge),
            by: PlayerRel::You,
        },
        &[gains(1)]
    ),
    triggered!(Trigger::SpellCopied(&Filter::ControlledByYou), &[gains(1)]),
    triggered!(
        Trigger::ShufflesLibrary(PlayerRel::EachOpponent),
        &[Effect::GainLifeFor {
            amount: Amount::Fixed(1),
            who: PlayerRel::EventPlayer,
        }]
    ),
    triggered!(
        Trigger::EntersFrom {
            from: ZoneRef::Graveyard,
            filter: &BEAR_CARDS,
        },
        &[gains(1)]
    ),
];

static DOES: &[AbilityDef] = &[
    activated!(
        cost!("{0}"),
        &[Effect::Explore {
            target: TargetSpec::ThisObject,
        }]
    ),
    activated!(
        cost!("{0}"),
        &[Effect::AddCounter {
            kind: CounterKind::Charge,
            amount: Amount::Fixed(3),
        }],
        target = Some(TargetSpec::Object(&Filter::CREATURE))
    ),
    activated!(
        cost!("{0}"),
        &[Effect::CopyTargetSpell { mods: &[] }],
        target = Some(TargetSpec::Spell(&Filter::Any))
    ),
    activated!(
        cost!("{0}"),
        &[Effect::ShuffleLibrary {
            who: PlayerRel::EachPlayer,
        }]
    ),
    activated!(
        cost!("{0}"),
        &[Effect::GraveyardToBattlefield {
            target: TargetSpec::CardInGraveyard(&Filter::CREATURE, PlayerRel::You),
            owner_control: false,
            counters: None,
        }],
        target = Some(TargetSpec::CardInGraveyard(
            &Filter::CREATURE,
            PlayerRel::You
        ))
    ),
    activated!(
        cost!("{0}"),
        &[Effect::AddCounter {
            kind: CounterKind::Time,
            amount: Amount::Fixed(1),
        }],
        target = Some(TargetSpec::Object(&Filter::CREATURE))
    ),
];

static CHANTS: &[AbilityDef] = &[baylee_cards_dsl::spell!(&[gains(100)])];

/// My listener and the creature that does it all, everybody at 20 life.
fn table() -> Bench {
    let of = |index, face, abilities| card(index, face, KeywordSet::EMPTY, abilities);
    let mut engine = bench_now(
        911,
        vec![
            of(EARS, face("Ears", "{2}", TypeSet::ENCHANTMENT), HEARS),
            of(DOER, creature_face("Doer", "{2}", 2, 2), DOES),
            of(IDOL, face("Idol", "{2}", TypeSet::ARTIFACT), &[]),
            of(BEAR, creature_face("Bear", "{0}", 2, 2), &[]),
            of(CHANT, face("Chant", "{0}", TypeSet::INSTANT), CHANTS),
        ],
        [
            Seat::with(&[EARS, DOER])
                .holding(&[IDOL, BEAR, BEAR, CHANT])
                .at(20),
            Seat::with(&[DOER]).at(20),
        ],
    );
    to_main(&mut engine, me());
    engine
}

fn doer(engine: &Bench, seat: PlayerId) -> ObjectId {
    objects(engine, ZoneLocation::Battlefield, DOER)
        .into_iter()
        .find(|&id| engine.state().object(id).unwrap().controller == seat)
        .unwrap()
}

/// Uses ability `index` of my creature on `target` and lets it all resolve.
/// The one question on the way, where the revealed card goes, leaves it.
#[track_caller]
fn does(engine: &mut Bench, index: u32, target: Option<ObjectId>) {
    let source = doer(engine, me());
    activate(engine, me(), source, index);
    if let Some(target) = target {
        let action = PlayerAction::ChooseTargets {
            objects: vec![target],
            players: Vec::new(),
        };
        engine.apply(me(), action).expect("offered");
    }
    walk_until(engine, |e| {
        matches!(e.pending(), Pending::Arrange { .. }) || e.state().zones.stack_is_empty()
    });
    if let Pending::Arrange { player, cards, .. } = engine.pending().clone() {
        let action = PlayerAction::Arrange {
            piles: vec![cards, Vec::new()],
        };
        engine.apply(player, action).expect("it stays on top");
    }
    settle(engine, me());
}

/// CR 701.44a and 701.44b: with a land on top, with another card, with none.
#[test]
fn exploring_tells_what_was_revealed() {
    let mut engine = table();
    does(&mut engine, 0, None);
    assert_eq!(life(&engine, me()), 31, "a land");
    let idol = the(&engine, ZoneLocation::Hand(me()), IDOL);
    let _ = engine.state.move_object(
        idol,
        ZoneLocation::Library(me()),
        crate::zone::ZonePosition::Top,
        crate::event::Cause::Effect,
    );
    engine.refresh_offer();
    does(&mut engine, 0, None);
    assert_eq!(life(&engine, me()), 132, "no land");
    let library: Vec<ObjectId> = engine
        .state()
        .zones
        .list(ZoneLocation::Library(me()))
        .clone();
    for card in library {
        move_to_graveyard(&mut engine, me(), card);
    }
    does(&mut engine, 0, None);
    assert_eq!(life(&engine, me()), 133, "no card at all");
}

/// CR 603.2c: three counters at once are three, of that kind alone and on
/// mine alone.
#[test]
fn every_counter_counts() {
    let mut engine = table();
    let (mine, theirs) = (doer(&engine, me()), doer(&engine, them()));
    does(&mut engine, 1, Some(mine));
    assert_eq!(life(&engine, me()), 23);
    does(&mut engine, 5, Some(mine));
    does(&mut engine, 1, Some(theirs));
    assert_eq!(life(&engine, me()), 23);
}

/// CR 707.10: a copy is not cast, and casting copies nothing.
#[test]
fn only_the_copy_of_a_spell() {
    let mut engine = table();
    let card = the(&engine, ZoneLocation::Hand(me()), CHANT);
    engine
        .apply(me(), PlayerAction::CastSpell { card })
        .expect("castable");
    does(&mut engine, 2, Some(card));
    assert_eq!(life(&engine, me()), 20 + 100 + 100 + 1);
}

/// The event's player is the one whose library it is, and my own is not asked
/// about. With an empty library it is a shuffle too (CR 701.24e).
#[test]
fn a_library_of_an_opponent_is_shuffled() {
    let mut engine = table();
    does(&mut engine, 3, None);
    assert_eq!([me(), them()].map(|who| life(&engine, who)), [20, 21]);
    let library: Vec<ObjectId> = engine
        .state()
        .zones
        .list(ZoneLocation::Library(them()))
        .clone();
    for card in library {
        move_to_graveyard(&mut engine, them(), card);
    }
    does(&mut engine, 3, None);
    assert_eq!(life(&engine, them()), 22);
}

#[test]
fn from_the_graveyard_and_from_nowhere_else() {
    let mut engine = table();
    let hand = objects(&engine, ZoneLocation::Hand(me()), BEAR);
    engine
        .apply(me(), PlayerAction::CastSpell { card: hand[0] })
        .expect("castable");
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), 20, "cast from hand");
    move_to_graveyard(&mut engine, me(), hand[1]);
    does(&mut engine, 4, Some(hand[1]));
    assert_eq!(life(&engine, me()), 21);
}
