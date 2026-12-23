//! Any number of cards no two of which are alike in one respect
//! (`Effect::PickDifferent`).
use super::*;
use crate::zone::{Zone, ZonePosition};
use baylee_cards_dsl::{
    Amount, CardPick, ChooseMove, ChooseZone, CopyCleanup, Filter, PickFrom, PlayerRel,
    SearchDistinct, TargetSpec,
};

const SCOUT: u32 = 8820;
const YEARS: u32 = 8821;
const MUSTER: u32 = 8822;
const PUP: u32 = 8823;
const WOLF: u32 = 8824;
const BEAR: u32 = 8825;
const FIELD: u32 = 8826;

static CREATURE_TO_HAND: CardPick = CardPick {
    filter: &Filter::CREATURE,
    to: ChooseMove::Hand,
};
static CARD_TO_HAND: CardPick = CardPick {
    filter: &Filter::Any,
    to: ChooseMove::Hand,
};
static CREATURE_THERE: CardPick = CardPick {
    filter: &Filter::And(&[Filter::CREATURE, Filter::Controller(PlayerRel::You)]),
    to: ChooseMove::None,
};

/// "Reveal the top five cards of your library. Put any number of creature
/// cards with different powers from among them into your hand. Put the rest on
/// the bottom of your library in a random order."
static SCOUTING: &[AbilityDef] = &[free(
    &[Effect::PickDifferent {
        from: PickFrom::RevealedTop(Amount::Fixed(5)),
        pick: &CREATURE_TO_HAND,
        differ: SearchDistinct::Powers,
        rest: ChooseMove::BottomOfLibraryRandom,
    }],
    None,
)];
/// "Return any number of cards with different mana values from your graveyard
/// to your hand."
static PASSING: &[AbilityDef] = &[free(
    &[Effect::PickDifferent {
        from: PickFrom::Zone(ChooseZone::Graveyard(PlayerRel::You)),
        pick: &CARD_TO_HAND,
        differ: SearchDistinct::ManaValues,
        rest: ChooseMove::None,
    }],
    None,
)];
/// "Choose any number of creatures you control with different names. For each
/// of them, create a token that's a copy of it."
static MUSTERING: &[AbilityDef] = &[free(
    &[Effect::CaptureAffected {
        first: &[Effect::PickDifferent {
            from: PickFrom::Zone(ChooseZone::Battlefield),
            pick: &CREATURE_THERE,
            differ: SearchDistinct::Names,
            rest: ChooseMove::None,
        }],
        then: &[Effect::ForEachRemembered {
            filter: &Filter::Any,
            effects: &[Effect::CreateTokenCopy {
                target: TargetSpec::EventObject,
                controller: PlayerRel::You,
                amount: Amount::Fixed(1),
                mods: &[],
                tapped: false,
                attacking: false,
                haste_until_eot: false,
                cleanup: CopyCleanup::None,
            }],
        }],
    }],
    None,
)];

/// A game in my main phase with `mine` in play, the first of them the source,
/// and `held` moved to `to`, the first of them the topmost.
fn table(mine: &[u32], held: &[u32], to: ZoneLocation) -> (Bench, ObjectId, Vec<ObjectId>) {
    let sign = |index, name, abilities| {
        let front = face(name, "{0}", TypeSet::ENCHANTMENT);
        card(index, front, KeywordSet::EMPTY, abilities)
    };
    let plain = |index, front| card(index, front, KeywordSet::EMPTY, &[]);
    let cards = vec![
        sign(SCOUT, "Scout", SCOUTING),
        sign(YEARS, "Years", PASSING),
        sign(MUSTER, "Muster", MUSTERING),
        plain(PUP, creature_face("Pup", "{1}", 2, 2)),
        plain(WOLF, creature_face("Wolf", "{1}{G}", 2, 2)),
        plain(BEAR, creature_face("Bear", "{1}{R}", 3, 3)),
        plain(FIELD, face("Field", "", TypeSet::LAND)),
    ];
    let seats = [Seat::with(mine).holding(held), Seat::default()];
    let mut e = bench_now(u64::from(mine[0]), cards, seats);
    to_main(&mut e, me());
    let mut there = Vec::new();
    for &index in held.iter().rev() {
        let id = objects(&e, ZoneLocation::Hand(me()), index)[0];
        let cause = crate::event::Cause::Effect;
        e.state
            .move_object(id, to, ZonePosition::Top, cause)
            .unwrap();
        there.insert(0, id);
    }
    let source = the(&e, ZoneLocation::Battlefield, mine[0]);
    (e, source, there)
}

/// The cards on offer now and how many of them one answer may name.
#[track_caller]
fn offered(e: &mut Bench) -> (Vec<ObjectId>, u8, u8) {
    walk_until(e, |e| matches!(e.pending(), Pending::ChooseCards { .. }));
    let Pending::ChooseCards {
        player,
        mut options,
        min,
        max,
        ..
    } = e.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!(player, me());
    options.sort_unstable();
    (options, min, max)
}

fn sorted(mut cards: Vec<ObjectId>) -> Vec<ObjectId> {
    cards.sort_unstable();
    cards
}

fn choose(e: &mut Bench, objects: &[ObjectId]) {
    let objects = objects.to_vec();
    e.apply(me(), PlayerAction::ChooseObjects { objects })
        .unwrap();
}

fn zones(e: &Bench, cards: &[ObjectId]) -> Vec<Zone> {
    let zone = |&id: &ObjectId| e.state().object(id).unwrap().zone;
    cards.iter().map(zone).collect()
}

/// Two creatures with power 2 exclude each other, so one is asked for at a
/// time and the other is gone from the offer; a land never was on it, and
/// nothing moves before the last answer.
#[test]
fn of_two_creatures_with_the_same_power_only_one_is_taken() {
    let library = ZoneLocation::Library(me());
    let (mut e, source, deck) = table(&[SCOUT], &[PUP, WOLF, BEAR, FIELD], library);
    activate(&mut e, me(), source, 0);
    assert_eq!(offered(&mut e), (sorted(deck[..3].to_vec()), 0, 1));
    choose(&mut e, &deck[1..2]);
    assert_eq!(zones(&e, &deck), [Zone::Library; 4]);
    assert_eq!(offered(&mut e), (vec![deck[2]], 0, 1));
    choose(&mut e, &deck[2..3]);
    settle(&mut e, me());
    assert_eq!(
        zones(&e, &deck),
        [Zone::Library, Zone::Hand, Zone::Hand, Zone::Library]
    );
    let list = e.state().zones.list(library);
    assert!(
        [deck[0], deck[3]]
            .iter()
            .all(|card| list[..3].contains(card))
    );
}

/// Where no two are alike one answer names them all, and none may be named.
#[test]
fn cards_that_differ_anyway_are_asked_for_at_once() {
    let graveyard = ZoneLocation::Graveyard(me());
    for (named, left) in [(vec![0, 1], vec![2]), (vec![], vec![0, 1, 2])] {
        let (mut e, source, cards) = table(&[YEARS], &[FIELD, PUP, WOLF], graveyard);
        activate(&mut e, me(), source, 0);
        assert_eq!(offered(&mut e), (sorted(cards.clone()), 0, 3));
        let picked: Vec<ObjectId> = named.iter().map(|&at: &usize| cards[at]).collect();
        choose(&mut e, &picked);
        settle(&mut e, me());
        for (at, &card) in cards.iter().enumerate() {
            let expected = if left.contains(&at) {
                Zone::Graveyard
            } else {
                Zone::Hand
            };
            assert_eq!(e.state().object(card).unwrap().zone, expected);
        }
    }
}

/// Wolf and Bear cost two each. An answer that names both is refused, and
/// naming none ends the choice with what was picked before.
#[test]
fn two_cards_with_the_same_mana_value_are_not_named_together() {
    let graveyard = ZoneLocation::Graveyard(me());
    let (mut e, source, cards) = table(&[YEARS], &[WOLF, BEAR, PUP], graveyard);
    activate(&mut e, me(), source, 0);
    assert_eq!(offered(&mut e), (sorted(cards.clone()), 0, 1));
    let objects = cards[..2].to_vec();
    assert!(
        e.apply(me(), PlayerAction::ChooseObjects { objects })
            .is_err()
    );
    choose(&mut e, &cards[1..2]);
    assert_eq!(offered(&mut e), (vec![cards[2]], 0, 1));
    choose(&mut e, &[]);
    settle(&mut e, me());
    assert_eq!(
        zones(&e, &cards),
        [Zone::Graveyard, Zone::Hand, Zone::Graveyard]
    );
}

/// Of two Wolves one is chosen, and each creature chosen is copied once.
#[test]
fn creatures_with_different_names_are_each_copied_once() {
    let hand = ZoneLocation::Hand(me());
    let (mut e, source, _) = table(&[MUSTER, WOLF, WOLF, BEAR], &[], hand);
    let field = ZoneLocation::Battlefield;
    let wolves = objects(&e, field, WOLF);
    let bear = the(&e, field, BEAR);
    activate(&mut e, me(), source, 0);
    let all = sorted(vec![wolves[0], wolves[1], bear]);
    assert_eq!(offered(&mut e), (all, 0, 1));
    choose(&mut e, &wolves[..1]);
    assert_eq!(offered(&mut e), (vec![bear], 0, 1));
    choose(&mut e, &[bear]);
    settle(&mut e, me());
    let named = |name: &str| {
        let list = e.state().zones.list(field);
        list.iter()
            .filter(|&&id| {
                let shown = e.state().object(id).unwrap().characteristics();
                e.state().names.get(shown.name) == name
            })
            .count()
    };
    assert_eq!((named("Wolf"), named("Bear")), (3, 2));
}
