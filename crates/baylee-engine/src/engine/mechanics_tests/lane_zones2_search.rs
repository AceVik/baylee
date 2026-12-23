//! `Effect::SearchAndReveal`: the cards found stay in the library while an
//! opponent chooses among them or one of them is cast (CR 701.23).
use super::*;
use crate::zone::{Zone, ZonePosition};
use baylee_cards_dsl::{
    Amount, ChooseMove, ChooseZone, Filter, Modifier, PlayCostMode, PlayCount, PlaySource,
    PlayerFilter, PlayerRel, SearchCount, SearchDistinct, TargetSpec, ZoneRef, static_ability,
};

const BARGAIN: u32 = 8660;
const NAMES: u32 = 8661;
const PAIR: u32 = 8662;
const POWERS: u32 = 8663;
const RAID: u32 = 8664;
const WARDEN: u32 = 8665;
const RELIC: u32 = 8666;
const IMP: u32 = 8667;
const OGRE: u32 = 8668;
const GIANT: u32 = 8669;
const FORK: u32 = 8659;

static THERE: Filter = Filter::InZone(ZoneRef::Library);
static NONLAND: Filter = Filter::Not(&Filter::LAND);
static NONLAND_THERE: Filter =
    Filter::And(&[Filter::Not(&Filter::LAND), Filter::InZone(ZoneRef::Library)]);

const fn search(filter: &'static Filter, count: SearchCount, distinct: SearchDistinct) -> Effect {
    Effect::SearchAndReveal {
        library: PlayerRel::You,
        graveyard: false,
        filter,
        count,
        distinct,
        reveal: true,
    }
}

const fn they_choose(n: u8, movement: ChooseMove, rest: ChooseMove) -> Effect {
    Effect::ChooseCardEx {
        chooser: PlayerRel::Chosen,
        zone: ChooseZone::Remembered,
        filter: &THERE,
        min: n,
        max: Amount::Fixed(n as u32),
        reveal_chosen: false,
        movement,
        not_chosen_movement: rest,
        then: &[],
        for_unchosen: &[],
    }
}

const SHUFFLE: Effect = Effect::ShuffleLibrary {
    who: PlayerRel::You,
};

/// "Search your library for three cards and reveal them. Target opponent
/// chooses one. Put that card into your hand and the rest into your
/// graveyard. Then shuffle."
static THREE: &[Effect] = &[Effect::CaptureAffected {
    first: &[search(
        &Filter::Any,
        SearchCount::Of(3),
        SearchDistinct::Nothing,
    )],
    then: &[
        they_choose(1, ChooseMove::Hand, ChooseMove::Graveyard),
        SHUFFLE,
    ],
}];

/// "… up to three nonland cards with different names … An opponent chooses
/// two of those cards. Put the chosen cards into your graveyard and the rest
/// into your hand."
static DIFFERENT: &[Effect] = &[Effect::CaptureAffected {
    first: &[search(
        &NONLAND,
        SearchCount::UpTo(3),
        SearchDistinct::Names,
    )],
    then: &[
        Effect::ChoosePlayerEx {
            chooser: PlayerRel::You,
            filter: PlayerFilter::Among(PlayerRel::EachOpponent),
            random: false,
            remember: false,
            if_none: &[],
            then: &[they_choose(2, ChooseMove::Graveyard, ChooseMove::Hand)],
        },
        SHUFFLE,
    ],
}];

/// "… for exactly two nonland cards that have different names."
static EXACTLY: &[Effect] = &[Effect::CaptureAffected {
    first: &[search(
        &NONLAND,
        SearchCount::Exactly(2),
        SearchDistinct::Names,
    )],
    then: &[
        they_choose(1, ChooseMove::Hand, ChooseMove::Graveyard),
        SHUFFLE,
    ],
}];

/// "… for up to two creature cards with different powers."
static BY_POWER: &[Effect] = &[Effect::CaptureAffected {
    first: &[search(
        &Filter::CREATURE,
        SearchCount::UpTo(2),
        SearchDistinct::Powers,
    )],
    then: &[
        Effect::ChooseCardEx {
            chooser: PlayerRel::You,
            zone: ChooseZone::Remembered,
            filter: &THERE,
            min: 0,
            max: Amount::Fixed(0),
            reveal_chosen: false,
            movement: ChooseMove::None,
            not_chosen_movement: ChooseMove::Hand,
            then: &[],
            for_unchosen: &[],
        },
        SHUFFLE,
    ],
}];

/// "Search target opponent's library for an artifact card. You may cast that
/// card without paying its mana cost. Then that player shuffles."
static RAIDING: &[Effect] = &[Effect::CaptureAffected {
    first: &[Effect::SearchAndReveal {
        library: PlayerRel::Chosen,
        graveyard: false,
        filter: &Filter::ARTIFACT,
        count: SearchCount::Of(1),
        distinct: SearchDistinct::Nothing,
        reveal: true,
    }],
    then: &[
        Effect::Play {
            source: PlaySource::Remembered,
            filter: &NONLAND_THERE,
            controller: PlayerRel::You,
            count: PlayCount::One,
            cost: PlayCostMode::WithoutPayingManaCost,
            cast_only: true,
            copy: false,
            exile_instead_of_graveyard: false,
            optional: true,
        },
        Effect::ShuffleLibrary {
            who: PlayerRel::Chosen,
        },
    ],
}];

/// "Search your library for a card, put it into your hand or graveyard, then
/// shuffle."
static EITHER: &[Effect] = &[Effect::CaptureAffected {
    first: &[Effect::SearchAndReveal {
        library: PlayerRel::You,
        graveyard: false,
        filter: &Filter::Any,
        count: SearchCount::Of(1),
        distinct: SearchDistinct::Nothing,
        reveal: false,
    }],
    then: &[
        Effect::ChooseCardEx {
            chooser: PlayerRel::You,
            zone: ChooseZone::Remembered,
            filter: &THERE,
            min: 0,
            max: Amount::Fixed(1),
            reveal_chosen: false,
            movement: ChooseMove::Hand,
            not_chosen_movement: ChooseMove::Graveyard,
            then: &[],
            for_unchosen: &[],
        },
        SHUFFLE,
    ],
}];

const OPPONENT: Option<TargetReq> = Some(TargetReq::one(TargetSpec::AnyOpponent));
static BARGAIN_ABILITIES: &[AbilityDef] = &[free(THREE, OPPONENT)];
static FORK_ABILITIES: &[AbilityDef] = &[free(EITHER, None)];
static NAMES_ABILITIES: &[AbilityDef] = &[free(DIFFERENT, None)];
static PAIR_ABILITIES: &[AbilityDef] = &[free(EXACTLY, OPPONENT)];
static POWERS_ABILITIES: &[AbilityDef] = &[free(BY_POWER, None)];
static RAID_ABILITIES: &[AbilityDef] = &[free(RAIDING, OPPONENT)];
/// "While an opponent is searching their library, they exile each card they
/// find. You control them while they search."
static WARDEN_ABILITIES: &[AbilityDef] = &[static_ability!(Filter::Any, Modifier::SearchTakeover)];

fn cards() -> Vec<&'static CardDef> {
    let make = |index, name, cost, types, abilities| {
        card(index, face(name, cost, types), KeywordSet::EMPTY, abilities)
    };
    let creature = |index, name, power| {
        card(
            index,
            creature_face(name, "{3}", power, 3),
            KeywordSet::EMPTY,
            &[],
        )
    };
    vec![
        make(
            BARGAIN,
            "Bargain",
            "{0}",
            TypeSet::ARTIFACT,
            BARGAIN_ABILITIES,
        ),
        make(FORK, "Fork", "{0}", TypeSet::ARTIFACT, FORK_ABILITIES),
        make(NAMES, "Names", "{0}", TypeSet::ARTIFACT, NAMES_ABILITIES),
        make(PAIR, "Pair", "{0}", TypeSet::ARTIFACT, PAIR_ABILITIES),
        make(POWERS, "Powers", "{0}", TypeSet::ARTIFACT, POWERS_ABILITIES),
        make(RAID, "Raid", "{0}", TypeSet::ARTIFACT, RAID_ABILITIES),
        make(
            WARDEN,
            "Warden",
            "{0}",
            TypeSet::ENCHANTMENT,
            WARDEN_ABILITIES,
        ),
        make(RELIC, "Relic", "{5}", TypeSet::ARTIFACT, &[]),
        creature(IMP, "Imp", 1),
        creature(OGRE, "Ogre", 3),
        creature(GIANT, "Giant", 3),
    ]
}

/// A game in which `hand` lies in the library of `owner` instead.
fn table(source: u32, owner: PlayerId, cards_there: &[u32], theirs: &[u32]) -> (Bench, ObjectId) {
    let mut seats = [Seat::with(&[source]), Seat::with(theirs)];
    seats[usize::from(owner.get())].hand = cards_there.to_vec();
    let mut e = bench_now(u64::from(source), cards(), seats);
    to_main(&mut e, me());
    let hand: Vec<ObjectId> = e
        .state()
        .zones
        .list(ZoneLocation::Hand(owner))
        .iter()
        .copied()
        .filter(|id| {
            e.state()
                .object(*id)
                .and_then(|o| o.card)
                .is_some_and(|c| c.index.get() >= RELIC)
        })
        .collect();
    for card in hand {
        e.state
            .move_object(
                card,
                ZoneLocation::Library(owner),
                ZonePosition::Top,
                crate::event::Cause::Effect,
            )
            .unwrap();
    }
    let source = the(&e, ZoneLocation::Battlefield, source);
    (e, source)
}

/// Activates the source's ability, the opponent its target where it has one.
fn begin(e: &mut Bench, source: ObjectId) {
    activate(e, me(), source, 0);
    if matches!(e.pending(), Pending::ChooseTargets { .. }) {
        e.apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![them()],
            },
        )
        .unwrap();
    }
}

/// The question about cards: who is asked, the options, and how many.
#[track_caller]
fn asked(e: &mut Bench) -> (PlayerId, Vec<ObjectId>, u8, u8) {
    walk_until(e, |e| matches!(e.pending(), Pending::ChooseCards { .. }));
    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        ..
    } = e.pending().clone()
    else {
        unreachable!()
    };
    (player, options, min, max)
}

#[track_caller]
fn answer(e: &mut Bench, seat: PlayerId, objects: &[ObjectId]) {
    e.apply(
        seat,
        PlayerAction::ChooseObjects {
            objects: objects.to_vec(),
        },
    )
    .unwrap();
}

fn there(e: &Bench, owner: PlayerId, index: u32) -> Vec<ObjectId> {
    objects(e, ZoneLocation::Library(owner), index)
}

fn zone(e: &Bench, card: ObjectId) -> Zone {
    e.state().object(card).unwrap().zone
}

fn count(e: &Bench, of: impl Fn(&crate::event::GameEvent) -> bool) -> usize {
    e.journal()
        .entries()
        .iter()
        .filter(|entry| of(&entry.event))
        .count()
}

fn shuffles(e: &Bench, whose: PlayerId) -> usize {
    count(
        e,
        |event| matches!(event, crate::event::GameEvent::Shuffled { player, .. } if *player == whose),
    )
}

/// Any three cards have to be found; the opponent sees them where they are
/// and chooses, and the shuffle comes last.
#[test]
fn an_opponent_chooses_among_the_cards_found() {
    let (mut e, source) = table(BARGAIN, me(), &[RELIC, IMP, OGRE], &[]);
    let before = shuffles(&e, me());
    begin(&mut e, source);
    let (player, options, min, max) = asked(&mut e);
    assert_eq!((player, min, max), (me(), 3, 3), "three cards, no fewer");
    assert!(options.len() > 3);
    let found: Vec<ObjectId> = [RELIC, IMP, OGRE]
        .iter()
        .map(|&index| there(&e, me(), index)[0])
        .collect();
    answer(&mut e, me(), &found);
    let (player, options, min, max) = asked(&mut e);
    assert_eq!((player, min, max), (them(), 1, 1));
    assert_eq!(options.len(), 3);
    assert!(found.iter().all(|card| zone(&e, *card) == Zone::Library));
    assert_eq!(shuffles(&e, me()), before, "not before they are gone");
    answer(&mut e, them(), &[found[1]]);
    settle(&mut e, me());
    let zones: Vec<Zone> = found.iter().map(|card| zone(&e, *card)).collect();
    assert_eq!(zones, [Zone::Graveyard, Zone::Hand, Zone::Graveyard]);
    assert_eq!(shuffles(&e, me()), before + 1);
}

/// Two copies cannot both be found, and either of them can: they are asked
/// for one by one, and an empty answer ends it.
#[test]
fn cards_with_different_names_are_named_one_by_one() {
    let (mut e, source) = table(NAMES, me(), &[RELIC, RELIC, IMP, OGRE], &[]);
    begin(&mut e, source);
    let (_, options, min, max) = asked(&mut e);
    assert_eq!((options.len(), min, max), (4, 0, 1));
    let relics = there(&e, me(), RELIC);
    let imp = there(&e, me(), IMP)[0];
    let ogre = there(&e, me(), OGRE)[0];
    answer(&mut e, me(), &[relics[1]]);
    // The other copy is out, so the rest can be named together.
    let (player, options, min, max) = asked(&mut e);
    assert_eq!((player, min, max), (me(), 0, 2));
    assert!(!options.contains(&relics[0]) && options.contains(&imp));
    answer(&mut e, me(), &[imp, ogre]);
    let (player, options, min, max) = asked(&mut e);
    assert_eq!((player, options.len(), min, max), (them(), 3, 2, 2));
    answer(&mut e, them(), &[relics[1], imp]);
    settle(&mut e, me());
    assert_eq!(zone(&e, relics[1]), Zone::Graveyard);
    assert_eq!(zone(&e, imp), Zone::Graveyard);
    assert_eq!(zone(&e, ogre), Zone::Hand);
    assert_eq!(zone(&e, relics[0]), Zone::Library);
}

/// One card is not exactly two: the second is asked for, and without it
/// nothing was found and nothing is shown.
#[test]
fn exactly_two_cards_are_found_or_none() {
    for second in [true, false] {
        let (mut e, source) = table(PAIR, me(), &[RELIC, IMP], &[]);
        let shown = |e: &Bench| {
            count(e, |event| {
                matches!(event, crate::event::GameEvent::Revealed { .. })
            })
        };
        let before = (shown(&e), shuffles(&e, me()));
        begin(&mut e, source);
        let (_, _, min, max) = asked(&mut e);
        assert_eq!((min, max), (0, 2));
        let relic = there(&e, me(), RELIC)[0];
        let imp = there(&e, me(), IMP)[0];
        answer(&mut e, me(), &[relic]);
        let (player, options, min, max) = asked(&mut e);
        assert_eq!((player, options, min, max), (me(), vec![imp], 0, 1));
        if second {
            answer(&mut e, me(), &[imp]);
            let (player, ..) = asked(&mut e);
            assert_eq!(player, them());
            answer(&mut e, them(), &[relic]);
        } else {
            answer(&mut e, me(), &[]);
        }
        settle(&mut e, me());
        let zones = (zone(&e, relic), zone(&e, imp));
        let after = (shown(&e), shuffles(&e, me()));
        if second {
            assert_eq!(zones, (Zone::Hand, Zone::Graveyard));
            assert_eq!(after, (before.0 + 1, before.1 + 1));
        } else {
            assert_eq!(zones, (Zone::Library, Zone::Library));
            assert_eq!(after, (before.0, before.1 + 1));
        }
    }
    // With one card there cannot be two of them.
    let (mut e, source) = table(PAIR, me(), &[RELIC, RELIC], &[]);
    begin(&mut e, source);
    let (_, options, min, max) = asked(&mut e);
    assert_eq!((options.len(), min, max), (0, 0, 0));
}

/// Two creatures of the same power are no pair.
#[test]
fn creatures_with_different_powers() {
    let (mut e, source) = table(POWERS, me(), &[IMP, OGRE, GIANT], &[]);
    begin(&mut e, source);
    let (_, options, min, max) = asked(&mut e);
    assert_eq!((options.len(), min, max), (3, 0, 1));
    let ogre = there(&e, me(), OGRE)[0];
    let imp = there(&e, me(), IMP)[0];
    answer(&mut e, me(), &[ogre]);
    let (_, options, ..) = asked(&mut e);
    assert_eq!(options, [imp]);
    answer(&mut e, me(), &[imp]);
    settle(&mut e, me());
    assert_eq!((zone(&e, ogre), zone(&e, imp)), (Zone::Hand, Zone::Hand));
}

/// The card found is cast from where it is, before its owner shuffles.
#[test]
fn a_card_found_in_an_opponents_library_is_cast() {
    for casts in [true, false] {
        let (mut e, source) = table(RAID, them(), &[RELIC], &[]);
        let before = shuffles(&e, them());
        let relic = there(&e, them(), RELIC)[0];
        begin(&mut e, source);
        let (player, options, min, _) = asked(&mut e);
        assert_eq!((player, options, min), (me(), vec![relic], 0));
        answer(&mut e, me(), &[relic]);
        let (player, options, ..) = asked(&mut e);
        assert_eq!((player, options), (me(), vec![relic]));
        assert_eq!(shuffles(&e, them()), before);
        let cast = if casts { vec![relic] } else { Vec::new() };
        answer(&mut e, me(), &cast);
        settle(&mut e, me());
        let played = e.state().object(relic).unwrap();
        if casts {
            assert_eq!((played.zone, played.controller), (Zone::Battlefield, me()));
        } else {
            assert_eq!(played.zone, Zone::Library);
        }
        assert_eq!(shuffles(&e, them()), before + 1);
    }
}

/// Whoever controls the search exiles what is found, so the opponent has
/// nothing to choose from.
#[test]
fn a_search_taken_over_leaves_nothing_to_choose() {
    let (mut e, source) = table(BARGAIN, me(), &[RELIC, IMP, OGRE], &[WARDEN]);
    let before = shuffles(&e, me());
    begin(&mut e, source);
    let (player, ..) = asked(&mut e);
    assert_eq!(player, them());
    let found: Vec<ObjectId> = [RELIC, IMP, OGRE]
        .iter()
        .map(|&index| there(&e, me(), index)[0])
        .collect();
    answer(&mut e, them(), &found);
    settle(&mut e, me());
    assert!(found.iter().all(|card| zone(&e, *card) == Zone::Exile));
    assert_eq!(shuffles(&e, me()), before + 1);
}

/// The card found goes to the hand or, not taken, to the graveyard; the
/// library is shuffled after it, and nobody is shown a card that went to the
/// hand.
#[test]
fn a_card_found_goes_to_the_hand_or_the_graveyard() {
    for (taken, zone_after) in [(true, Zone::Hand), (false, Zone::Graveyard)] {
        let (mut e, source) = table(FORK, me(), &[RELIC, IMP], &[]);
        let before = shuffles(&e, me());
        begin(&mut e, source);
        let (player, _, min, max) = asked(&mut e);
        assert_eq!((player, min, max), (me(), 1, 1), "a card there is found");
        let relic = there(&e, me(), RELIC)[0];
        answer(&mut e, me(), &[relic]);
        let (player, options, min, max) = asked(&mut e);
        assert_eq!((player, options, min, max), (me(), vec![relic], 0, 1));
        assert_eq!(shuffles(&e, me()), before, "not before it is gone");
        answer(&mut e, me(), if taken { &[relic] } else { &[] });
        settle(&mut e, me());
        assert_eq!(zone(&e, relic), zone_after);
        assert_eq!(shuffles(&e, me()), before + 1);
        let shown = count(&e, |event| {
            matches!(event, crate::event::GameEvent::Revealed { .. })
        });
        assert_eq!(shown, 0, "taken: {taken}");
    }
}
