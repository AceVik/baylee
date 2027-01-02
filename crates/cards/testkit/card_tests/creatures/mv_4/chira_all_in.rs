//! `cards/creatures/mv_4/chira_all_in.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn chira() -> CardIndex {
    card_index("f6552921-f949-4f3c-b75d-718c106d712b")
}

/// How often Chira triggered: the counters, which are as many as the tapped
/// Treasures.
#[track_caller]
fn bets(e: &Engine<RegistryLookup>) -> usize {
    let rogue = kit::obj(e, P0, chira());
    let counters = usize::from(counters_on(e, rogue, CounterKind::P1P1));
    let treasures: Vec<ObjectId> = e
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .filter(|id| {
            let o = e.state().object(*id).unwrap();
            o.card.is_none()
                && o.controller == P0
                && e.state().names.get(o.characteristics().name) == "Treasure"
        })
        .collect();
    assert!(treasures.iter().all(|id| kit::tapped(e, *id)));
    assert_eq!(counters, treasures.len());
    counters
}

/// Chira beside `mine`, with `hand`.
fn table(
    mine: &[CardIndex],
    hand: &[CardIndex],
    their_hand: &[CardIndex],
) -> Engine<RegistryLookup> {
    seeded(SEED, mine, hand, their_hand)
}

/// The same with the seed the coins fall by.
fn seeded(
    seed: u64,
    mine: &[CardIndex],
    hand: &[CardIndex],
    their_hand: &[CardIndex],
) -> Engine<RegistryLookup> {
    let mut board = vec![chira()];
    board.extend(mine);
    kit::game_now(seed, &board, &[index::GRIZZLY_BEARS], hand, their_hand)
}

/// Lets everything resolve. What is asked on the way is answered with the
/// first cards offered, "yes", and player 1.
fn rest(e: &mut Engine<RegistryLookup>) {
    for _ in 0..80 {
        let (player, action) = match e.pending().clone() {
            Pending::Priority { .. } if stack_is_empty(e) => return,
            Pending::Priority { player, .. } => (player, PlayerAction::PassPriority),
            Pending::ChooseTargets {
                player,
                options,
                player_options,
                min,
                ..
            } => {
                let at_players = player_options.contains(&P1);
                let action = PlayerAction::ChooseTargets {
                    objects: if at_players {
                        vec![]
                    } else {
                        options
                            .into_iter()
                            .take(usize::try_from(min).unwrap())
                            .collect()
                    },
                    players: if at_players { vec![P1] } else { vec![] },
                };
                (player, action)
            }
            Pending::YesNo { player, .. } => (player, PlayerAction::YesNo(true)),
            other => panic!("unexpected: {other:?}"),
        };
        e.apply(player, action).unwrap();
    }
    panic!("still going: {:?}", e.pending());
}

fn red(e: &mut Engine<RegistryLookup>, n: u32) {
    kit::float(e, P0, &[(ManaColor::Red, n)]);
}

/// An effect, a cost of a spell and a cost of an ability that discard at
/// random are one bet each.
#[test]
fn discarding_at_random() {
    let lands = [forest(), forest()];
    let mut e = table(
        &[],
        &[&[index::DESPERATE_RAVINGS], &lands[..]].concat(),
        &[],
    );
    red(&mut e, 2);
    cast_with_floating(&mut e, P0, index::DESPERATE_RAVINGS);
    rest(&mut e);
    assert_eq!(bets(&e), 1, "an effect");

    let mut e = table(&[index::STORMBIND], &lands, &[]);
    red(&mut e, 2);
    activate(&mut e, P0, index::STORMBIND, 0);
    rest(&mut e);
    assert_eq!(bets(&e), 1, "the cost of an ability");

    let mut e = table(&[], &[&[index::SONIC_BURST], &lands[..]].concat(), &[]);
    red(&mut e, 2);
    cast_with_floating(&mut e, P0, index::SONIC_BURST);
    rest(&mut e);
    assert_eq!(bets(&e), 1, "the cost of a spell");
}

/// What an opponent discards is none of yours, and a discard you choose is
/// not at random. Two cards at once are one bet, whoever made you.
#[test]
fn whose_discard_it_is() {
    let mut e = table(
        &[],
        &[
            index::HYMN_TO_TOURACH,
            index::CAREFUL_STUDY,
            forest(),
            forest(),
        ],
        &[
            index::HYMN_TO_TOURACH,
            index::HYMN_TO_TOURACH,
            index::HYMN_TO_TOURACH,
        ],
    );
    let hymn = |e: &mut Engine<RegistryLookup>, by: PlayerId, at: PlayerId| {
        kit::float(e, by, &[(ManaColor::Black, 2)]);
        cast_with_floating(e, by, index::HYMN_TO_TOURACH);
        kit::aim_player(e, at);
        rest(e);
    };
    let study = in_hand(&e, P0, index::CAREFUL_STUDY).unwrap();
    kit::float(&mut e, P0, &[(ManaColor::Blue, 1)]);
    kit::cast_until_asked(&mut e, P0, index::CAREFUL_STUDY);
    let Pending::ChooseCards { options, .. } = e.pending().clone() else {
        panic!("two to discard, got {:?}", e.pending());
    };
    let forests: Vec<ObjectId> = options
        .into_iter()
        .filter(|id| Some(*id) != in_hand(&e, P0, index::HYMN_TO_TOURACH))
        .take(2)
        .collect();
    kit::choose(&mut e, &forests);
    rest(&mut e);
    assert_eq!(kit::zone_of(&e, study), Zone::Graveyard);
    assert_eq!(bets(&e), 0, "chosen");
    hymn(&mut e, P0, P1);
    assert_eq!(bets(&e), 0, "theirs");
    kit::next_main(&mut e, P1);
    let before = kit::cards_in_hand(&e, P0);
    hymn(&mut e, P1, P0);
    assert_eq!(before - kit::cards_in_hand(&e, P0), 2);
    assert_eq!(bets(&e), 1);
}

/// A target and a mode picked at random are one bet each.
#[test]
fn targets_and_modes_at_random() {
    let mut e = table(&[index::GOBLIN_TEST_PILOT, index::CULT_OF_SKARO], &[], &[]);
    activate(&mut e, P0, index::GOBLIN_TEST_PILOT, 0);
    assert_eq!(
        e.state().zones.list(ZoneLocation::Stack).len(),
        2,
        "as the target is picked, before anything resolves"
    );
    rest(&mut e);
    assert_eq!(bets(&e), 1);
    let cult = kit::obj(&e, P0, index::CULT_OF_SKARO);
    kit::attack(&mut e, &[cult]);
    assert_eq!(bets(&e), 2);
}

/// A coin is one bet, two coins flipped for it are one as well, and every
/// flip of "until you lose" is one of its own.
#[test]
fn coins() {
    let mut e = table(&[index::GOBLIN_LYRE], &[], &[]);
    activate(&mut e, P0, index::GOBLIN_LYRE, 0);
    rest(&mut e);
    assert_eq!(bets(&e), 1);

    let mut e = table(&[index::GOBLIN_LYRE, index::KRARK_S_THUMB], &[], &[]);
    activate(&mut e, P0, index::GOBLIN_LYRE, 0);
    rest(&mut e);
    assert_eq!(bets(&e), 1, "two coins, one time");

    let most = (1..8)
        .map(|seed| {
            let mut e = seeded(seed, &[], &[index::FIERY_GAMBIT], &[]);
            red(&mut e, 3);
            cast_with_floating(&mut e, P0, index::FIERY_GAMBIT);
            rest(&mut e);
            let flips = e
                .journal()
                .entries()
                .iter()
                .filter(|entry| {
                    matches!(
                        entry.event,
                        baylee_engine::event::GameEvent::CoinFlipped { .. }
                    )
                })
                .count();
            assert_eq!(bets(&e), flips);
            flips
        })
        .max();
    assert!(most >= Some(2), "no seed wins a flip: {most:?}");
}

/// Dice: an ability's, and several at once as a permanent enters.
#[test]
fn dice() {
    let mut e = table(&[index::VEXING_PUZZLEBOX], &[index::NEVERWINTER_HYDRA], &[]);
    activate(&mut e, P0, index::VEXING_PUZZLEBOX, 1);
    let Pending::ChooseColor { .. } = e.pending() else {
        panic!("a color, got {:?}", e.pending());
    };
    e.apply(P0, PlayerAction::ChooseColor(ManaColor::Green))
        .unwrap();
    rest(&mut e);
    assert_eq!(bets(&e), 1);
    kit::float(&mut e, P0, &[(ManaColor::Green, 5)]);
    let hydra = in_hand(&e, P0, index::NEVERWINTER_HYDRA).unwrap();
    cast_with_floating(&mut e, P0, index::NEVERWINTER_HYDRA);
    e.apply(P0, PlayerAction::ChooseNumber(2)).unwrap();
    rest(&mut e);
    assert!(counters_on(&e, hydra, CounterKind::P1P1) >= 2);
    assert_eq!(bets(&e), 2, "two dice, one roll");
}

/// Chance that is none of the five: cards returned at random, and one of
/// three chosen targets picked at random.
#[test]
fn other_chance_is_no_bet() {
    let mut e = table(
        &[index::ORNITHOPTER, index::MEMNITE],
        &[
            index::MAKE_A_WISH,
            index::WILD_SWING,
            index::SHOCK,
            index::SHOCK,
            index::GRIZZLY_BEARS,
        ],
        &[],
    );
    for card in [index::SHOCK, index::SHOCK, index::GRIZZLY_BEARS] {
        kit::into_graveyard(&mut e, P0, card);
    }
    kit::float(&mut e, P0, &[(ManaColor::Green, 4)]);
    cast_with_floating(&mut e, P0, index::MAKE_A_WISH);
    rest(&mut e);
    assert_eq!(kit::cards_in_hand(&e, P0), 3, "two came back");
    assert_eq!(bets(&e), 0);
    let others = [
        kit::obj(&e, P0, index::ORNITHOPTER),
        kit::obj(&e, P0, index::MEMNITE),
        kit::obj(&e, P1, index::GRIZZLY_BEARS),
    ];
    red(&mut e, 4);
    cast_with_floating(&mut e, P0, index::WILD_SWING);
    kit::aim(&mut e, &others, &[]);
    rest(&mut e);
    let left = others
        .iter()
        .filter(|id| kit::zone_of(&e, **id) == Zone::Battlefield);
    assert_eq!(left.count(), 2, "one of the three targets is destroyed");
    assert_eq!(bets(&e), 0);
}

/// The Treasure still comes when Chira is gone by then.
#[test]
fn a_bet_pays_after_chira_died() {
    let mut e = table(&[index::GOBLIN_LYRE], &[], &[index::MURDER]);
    let rogue = kit::obj(&e, P0, chira());
    activate(&mut e, P0, index::GOBLIN_LYRE, 0);
    kit::aim(&mut e, &[], &[P1]);
    // Both pass for the Lyre, then player 0 with Chira's trigger waiting.
    for _ in 0..3 {
        kit::pass_once(&mut e);
    }
    kit::float(&mut e, P1, &[(ManaColor::Black, 3)]);
    cast_with_floating(&mut e, P1, index::MURDER);
    kit::aim(&mut e, &[rogue], &[]);
    rest(&mut e);
    assert_eq!(kit::zone_of(&e, rogue), Zone::Graveyard);
    assert_eq!(kit::token_names(&e, P0), ["Treasure"]);
}
