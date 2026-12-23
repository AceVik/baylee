//! [`Effect::ChooseWith`]: a choice of cards another player makes, one held
//! to a total and one of a counted number.
use super::*;
use crate::choice::{CardTotal, Measure};
use crate::zone::{Zone, ZonePosition};
use baylee_cards_dsl::{
    Amount, ChooseMove, ChooseZone, ChosenCount, ChosenTotal, Filter, Find, PeekPickDest,
    PeekRestDest, PlayerRel, TargetReq, TargetSpec,
};

const SKY: u32 = 8720;
const MURMUR: u32 = 8721;
const GAZE: u32 = 8722;
const CYLIX: u32 = 8723;
const ONE: u32 = 8724;
const TWO: u32 = 8725;
const THREE: u32 = 8726;
const TRICK: u32 = 8727;
const RESCUE: u32 = 8728;
const HULK: u32 = 8729;
const FEW: u32 = 8730;
const BEAR: u32 = 8731;
const OGRE: u32 = 8732;

const fn look(
    library: PlayerRel,
    count: u32,
    shown: bool,
    filter: &'static Filter,
    picks: (u8, u8),
    picked: PeekPickDest,
    rest: PeekRestDest,
) -> Effect {
    Effect::PeekAndReveal {
        library,
        count: Amount::Fixed(count),
        reveal_all: shown,
        reveal_chosen: false,
        filter,
        min_pick: picks.0,
        max_pick: picks.1,
        picked,
        rest,
        if_picked: &[],
    }
}

/// "Look at the top four cards of your library. Put any number of artifact
/// cards with total mana value 4 or less from among them onto the
/// battlefield. Put the rest into your graveyard."
static UNDER_FOUR: &[Effect] = &[Effect::ChooseWith {
    by: PlayerRel::You,
    count: None,
    most: Some((ChosenTotal::ManaValue, Amount::Fixed(4))),
    effect: &look(
        PlayerRel::You,
        4,
        false,
        &Filter::ARTIFACT,
        (0, u8::MAX),
        PeekPickDest::Battlefield { tapped: false },
        PeekRestDest::Graveyard,
    ),
}];
/// "Reveal the top three cards of your library. An opponent chooses one of
/// them. Put that card into your graveyard and the rest into your hand."
static MURMURING: &[Effect] = &[
    Effect::ChoosePlayerFrom {
        among: PlayerRel::EachOpponent,
    },
    Effect::ChooseWith {
        by: PlayerRel::Chosen,
        count: None,
        most: None,
        effect: &look(
            PlayerRel::You,
            3,
            true,
            &Filter::Any,
            (1, 1),
            PeekPickDest::Graveyard,
            PeekRestDest::Hand,
        ),
    },
];
/// "Look at the top four cards of your library. Put X of them into your hand
/// and the rest into your graveyard", X the lands you control.
static GAZING: &[Effect] = &[Effect::ChooseWith {
    by: PlayerRel::You,
    count: Some(ChosenCount::Of(Amount::Fixed(2))),
    most: None,
    effect: &look(
        PlayerRel::You,
        4,
        false,
        &Filter::Any,
        (0, u8::MAX),
        PeekPickDest::Hand,
        PeekRestDest::Graveyard,
    ),
}];
/// "Target player looks at the top three cards of their library, puts one of
/// them back on top, then exiles the rest."
static SORTING: &[Effect] = &[Effect::ChooseWith {
    by: PlayerRel::Chosen,
    count: None,
    most: None,
    effect: &look(
        PlayerRel::Chosen,
        3,
        false,
        &Filter::Any,
        (1, 1),
        PeekPickDest::TopOfLibrary,
        PeekRestDest::Exile,
    ),
}];

const fn under_four(of: ChosenTotal, effect: &'static Effect) -> Effect {
    Effect::ChooseWith {
        by: PlayerRel::You,
        count: None,
        most: Some((of, Amount::Fixed(4))),
        effect,
    }
}
/// "Return any number of creature cards with total power 4 or less from your
/// graveyard to the battlefield."
static RESCUING: &[Effect] = &[under_four(
    ChosenTotal::Power,
    &Effect::ChooseCard {
        chooser: PlayerRel::You,
        zone: ChooseZone::Graveyard(PlayerRel::You),
        filter: &Filter::CREATURE,
        min: 0,
        max: Amount::Fixed(255),
        movement: ChooseMove::Battlefield { tapped: false },
        then: &[],
    },
)];
/// "Search your library for any number of artifact cards with total mana value
/// 4 or less, put them onto the battlefield, then shuffle."
static SEARCHING: &[Effect] = &[under_four(
    ChosenTotal::ManaValue,
    &Effect::SearchLibraryUpTo {
        filter: &Filter::ARTIFACT,
        count: Amount::Fixed(255),
        find: &Find::BATTLEFIELD,
    },
)];
static THEIR_CREATURES: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::ControlledBy(PlayerRel::EventPlayer),
]);
static THE_OTHERS: Filter = Filter::And(&[Filter::CREATURE, Filter::NotRemembered]);
/// "Each player chooses any number of creatures they control with total power
/// 4 or less, then sacrifices all other creatures they control."
static KEEPING: &[Effect] = &[Effect::CaptureAffected {
    first: &[Effect::ForEachPlayer {
        players: PlayerRel::EachPlayer,
        effects: &[under_four(
            ChosenTotal::Power,
            &Effect::ChooseCard {
                chooser: PlayerRel::EventPlayer,
                zone: ChooseZone::Battlefield,
                filter: &THEIR_CREATURES,
                min: 0,
                max: Amount::Fixed(u32::MAX),
                movement: ChooseMove::None,
                then: &[],
            },
        )],
    }],
    then: &[Effect::SacrificeAll {
        filter: &THE_OTHERS,
    }],
}];

static SKY_ABILITIES: &[AbilityDef] = &[free(UNDER_FOUR, None)];
static MURMUR_ABILITIES: &[AbilityDef] = &[free(MURMURING, None)];
static GAZE_ABILITIES: &[AbilityDef] = &[free(GAZING, None)];
static RESCUE_ABILITIES: &[AbilityDef] = &[free(RESCUING, None)];
static HULK_ABILITIES: &[AbilityDef] = &[free(SEARCHING, None)];
static FEW_ABILITIES: &[AbilityDef] = &[free(KEEPING, None)];
static CYLIX_ABILITIES: &[AbilityDef] =
    &[free(SORTING, Some(TargetReq::one(TargetSpec::AnyPlayer)))];

fn cards() -> Vec<&'static CardDef> {
    let make = |index, name, cost, types, abilities| {
        card(index, face(name, cost, types), KeywordSet::EMPTY, abilities)
    };
    vec![
        make(SKY, "Sky", "{0}", TypeSet::ARTIFACT, SKY_ABILITIES),
        make(MURMUR, "Murmur", "{0}", TypeSet::ARTIFACT, MURMUR_ABILITIES),
        make(GAZE, "Gaze", "{0}", TypeSet::ARTIFACT, GAZE_ABILITIES),
        make(CYLIX, "Cylix", "{0}", TypeSet::ARTIFACT, CYLIX_ABILITIES),
        make(ONE, "One", "{1}", TypeSet::ARTIFACT, &[]),
        make(TWO, "Two", "{2}", TypeSet::ARTIFACT, &[]),
        make(THREE, "Three", "{3}", TypeSet::ARTIFACT, &[]),
        make(TRICK, "Trick", "{1}", TypeSet::INSTANT, &[]),
        make(RESCUE, "Rescue", "{0}", TypeSet::ARTIFACT, RESCUE_ABILITIES),
        make(HULK, "Hulk", "{0}", TypeSet::ARTIFACT, HULK_ABILITIES),
        make(FEW, "Few", "{0}", TypeSet::ARTIFACT, FEW_ABILITIES),
        card(
            BEAR,
            creature_face("Bear", "{1}{G}", 2, 2),
            KeywordSet::EMPTY,
            &[],
        ),
        card(
            OGRE,
            creature_face("Ogre", "{2}{R}", 3, 3),
            KeywordSet::EMPTY,
            &[],
        ),
    ]
}

/// A game with `source` in play and `cards` moved to `place`, the first of
/// them last.
fn table_with(
    source: u32,
    owner: PlayerId,
    held: &[u32],
    place: ZoneLocation,
) -> (Bench, ObjectId, Vec<ObjectId>) {
    let seat = |who| {
        let seat = if who == me() {
            Seat::with(&[source])
        } else {
            Seat::default()
        };
        if who == owner {
            seat.holding(held)
        } else {
            seat
        }
    };
    let seats = [seat(me()), seat(them())];
    let mut e = bench_now(u64::from(source), cards(), seats);
    to_main(&mut e, me());
    let mut ids = Vec::new();
    for &index in held.iter().rev() {
        let id = objects(&e, ZoneLocation::Hand(owner), index)[0];
        e.state
            .move_object(id, place, ZonePosition::Top, crate::event::Cause::Effect)
            .unwrap();
        ids.insert(0, id);
    }
    let source = the(&e, ZoneLocation::Battlefield, source);
    (e, source, ids)
}

/// The same with the cards on top of `owner`'s library, the first topmost.
fn table(source: u32, owner: PlayerId, top: &[u32]) -> (Bench, ObjectId, Vec<ObjectId>) {
    table_with(source, owner, top, ZoneLocation::Library(owner))
}

fn asked(e: &mut Bench) -> (PlayerId, Vec<ObjectId>, (u8, u8), Option<CardTotal>) {
    walk_until(e, |e| matches!(e.pending(), Pending::ChooseCards { .. }));
    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        total,
        ..
    } = e.pending().clone()
    else {
        panic!("{:?}", e.pending())
    };
    (player, options, (min, max), total)
}

fn zones(e: &Bench, ids: &[ObjectId]) -> Vec<Zone> {
    ids.iter()
        .map(|id| e.state().object(*id).unwrap().zone)
        .collect()
}

#[test]
fn the_cards_chosen_add_up_to_no_more_than_the_card_says() {
    let (mut e, sky, top) = table(SKY, me(), &[ONE, TWO, TRICK, THREE]);
    activate(&mut e, me(), sky, 0);
    let (player, options, picks, total) = asked(&mut e);
    assert_eq!(
        (player, options, picks),
        (me(), vec![top[0], top[1], top[3]], (0, 3))
    );
    assert_eq!(
        total,
        Some(CardTotal {
            of: Measure::ManaValue,
            weights: vec![1, 2, 3],
            at_least: None,
            at_most: Some(4),
        })
    );
    let choose = |objects: Vec<ObjectId>| PlayerAction::ChooseObjects { objects };
    assert!(e.apply(me(), choose(vec![top[1], top[3]])).is_err());
    e.apply(me(), choose(vec![top[0], top[3]])).unwrap();
    settle(&mut e, me());
    assert_eq!(
        zones(&e, &top),
        [
            Zone::Battlefield,
            Zone::Graveyard,
            Zone::Graveyard,
            Zone::Battlefield
        ]
    );
}

#[test]
fn an_opponent_chooses_among_my_revealed_cards() {
    let (mut e, murmur, top) = table(MURMUR, me(), &[ONE, TWO, TRICK]);
    activate(&mut e, me(), murmur, 0);
    let (player, options, picks, total) = asked(&mut e);
    assert_eq!((player, options, picks), (them(), top.clone(), (1, 1)));
    assert_eq!(total, None);
    let choice = PlayerAction::ChooseObjects {
        objects: vec![top[1]],
    };
    assert!(e.apply(me(), choice.clone()).is_err());
    e.apply(them(), choice).unwrap();
    settle(&mut e, me());
    assert_eq!(zones(&e, &top), [Zone::Hand, Zone::Graveyard, Zone::Hand]);
}

#[test]
fn a_counted_number_of_cards_is_taken() {
    let (mut e, gaze, top) = table(GAZE, me(), &[ONE, TWO, THREE, TRICK]);
    activate(&mut e, me(), gaze, 0);
    let (player, options, picks, _) = asked(&mut e);
    assert_eq!((player, options, picks), (me(), top.clone(), (2, 2)));
    e.apply(
        me(),
        PlayerAction::ChooseObjects {
            objects: vec![top[0], top[3]],
        },
    )
    .unwrap();
    settle(&mut e, me());
    assert_eq!(
        zones(&e, &top),
        [Zone::Hand, Zone::Graveyard, Zone::Graveyard, Zone::Hand]
    );
}

/// Only the player whose library it is sees the three cards.
#[test]
fn the_target_player_sorts_their_own_library() {
    let (mut e, cylix, top) = table(CYLIX, them(), &[ONE, TWO, TRICK]);
    activate(&mut e, me(), cylix, 0);
    e.apply(
        me(),
        PlayerAction::ChooseTargets {
            objects: vec![],
            players: vec![them()],
        },
    )
    .unwrap();
    let (player, options, picks, _) = asked(&mut e);
    assert_eq!((player, options, picks), (them(), top.clone(), (1, 1)));
    assert_eq!(e.inspected_cards(), top);
    e.apply(
        them(),
        PlayerAction::ChooseObjects {
            objects: vec![top[2]],
        },
    )
    .unwrap();
    settle(&mut e, me());
    assert_eq!(zones(&e, &top), [Zone::Exile, Zone::Exile, Zone::Library]);
    let library = e.state().zones.list(ZoneLocation::Library(them()));
    assert_eq!(library.last(), Some(&top[2]));
}

#[test]
fn a_return_from_the_graveyard_is_held_to_total_power() {
    let place = ZoneLocation::Graveyard(me());
    let (mut e, rescue, _) = table_with(RESCUE, me(), &[BEAR, BEAR, OGRE], place);
    activate(&mut e, me(), rescue, 0);
    let (player, options, picks, total) = asked(&mut e);
    assert_eq!((player, options.len(), picks), (me(), 3, (0, 3)));
    let total = total.unwrap();
    assert_eq!((total.of, total.at_most), (Measure::Power, Some(4)));
    let power = |id: &ObjectId| e.state().object(*id).unwrap().characteristics().power;
    let bears: Vec<ObjectId> = options
        .iter()
        .copied()
        .filter(|id| power(id) == Some(2))
        .collect();
    let ogre: Vec<ObjectId> = options
        .iter()
        .copied()
        .filter(|id| power(id) == Some(3))
        .collect();
    let mixed = vec![bears[0], ogre[0]];
    assert!(
        e.apply(me(), PlayerAction::ChooseObjects { objects: mixed })
            .is_err()
    );
    e.apply(
        me(),
        PlayerAction::ChooseObjects {
            objects: bears.clone(),
        },
    )
    .unwrap();
    settle(&mut e, me());
    assert_eq!(zones(&e, &bears), [Zone::Battlefield, Zone::Battlefield]);
    assert_eq!(zones(&e, &ogre), [Zone::Graveyard]);
}

#[test]
fn a_search_is_held_to_total_mana_value() {
    let (mut e, hulk, top) = table(HULK, me(), &[ONE, TWO, THREE]);
    activate(&mut e, me(), hulk, 0);
    let (player, options, picks, total) = asked(&mut e);
    assert_eq!(player, me());
    assert_eq!(picks.0, 0);
    let total = total.unwrap();
    assert_eq!(total.at_most, Some(4));
    assert_eq!(total.weights.len(), options.len());
    let choose = |objects: Vec<ObjectId>| PlayerAction::ChooseObjects { objects };
    assert!(e.apply(me(), choose(vec![top[1], top[2]])).is_err());
    e.apply(me(), choose(vec![top[0], top[2]])).unwrap();
    settle(&mut e, me());
    assert_eq!(
        zones(&e, &top),
        [Zone::Battlefield, Zone::Library, Zone::Battlefield]
    );
}

/// Everybody chooses first, and nothing is sacrificed before the last one has
/// (CR 101.4).
#[test]
fn each_player_keeps_creatures_up_to_the_total() {
    let seats = [
        Seat::with(&[FEW, BEAR, OGRE]),
        Seat::with(&[BEAR, BEAR, OGRE]),
    ];
    let mut e = bench_now(8730, cards(), seats);
    to_main(&mut e, me());
    let few = the(&e, ZoneLocation::Battlefield, FEW);
    activate(&mut e, me(), few, 0);
    let (player, mine, picks, total) = asked(&mut e);
    assert_eq!((player, mine.len(), picks), (me(), 2, (0, 2)));
    assert_eq!(total.unwrap().at_most, Some(4));
    let power = |e: &Bench, id: ObjectId| e.state().object(id).unwrap().characteristics().power;
    let ogre: Vec<ObjectId> = mine
        .iter()
        .copied()
        .filter(|&id| power(&e, id) == Some(3))
        .collect();
    assert!(
        e.apply(
            me(),
            PlayerAction::ChooseObjects {
                objects: mine.clone()
            }
        )
        .is_err()
    );
    e.apply(
        me(),
        PlayerAction::ChooseObjects {
            objects: ogre.clone(),
        },
    )
    .unwrap();
    let (player, theirs, picks, _) = asked(&mut e);
    assert_eq!((player, theirs.len(), picks), (them(), 3, (0, 3)));
    assert_eq!(zones(&e, &mine), [Zone::Battlefield, Zone::Battlefield]);
    let bears: Vec<ObjectId> = theirs
        .iter()
        .copied()
        .filter(|&id| power(&e, id) == Some(2))
        .collect();
    e.apply(
        them(),
        PlayerAction::ChooseObjects {
            objects: bears.clone(),
        },
    )
    .unwrap();
    settle(&mut e, me());
    let left: Vec<ObjectId> = e
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .filter(|id| *id != few)
        .collect();
    let mut kept = [ogre, bears].concat();
    kept.sort_unstable();
    let mut left = left;
    left.sort_unstable();
    assert_eq!(left, kept);
}
