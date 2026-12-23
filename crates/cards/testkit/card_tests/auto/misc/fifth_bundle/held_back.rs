//! Six cards that waited for a reading of their own, each played as it is
//! printed.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_engine::choice::CastModeKind;
use baylee_engine::event::GameEvent;
use lk::{P0, P1};

type Game = Engine<RegistryLookup>;

/// Lets the stack empty and returns the yes/no questions asked on the way. Each
/// is answered with `yes`; a card question takes what it offers of `pick`, or
/// else the first card, and a target question nothing but `pick`.
#[track_caller]
fn play(e: &mut Game, yes: bool, pick: &[ObjectId]) -> Vec<YesNoPrompt> {
    let mut asked = Vec::new();
    for _ in 0..80 {
        let (player, action) = match e.pending().clone() {
            Pending::Priority { .. } if stack_is_empty(e) => return asked,
            Pending::Priority { player, .. } => (player, PlayerAction::PassPriority),
            Pending::YesNo { player, prompt, .. } => {
                asked.push(prompt);
                (player, PlayerAction::YesNo(yes))
            }
            Pending::ChooseCards {
                player,
                options,
                max,
                ..
            } => {
                let mut objects: Vec<ObjectId> = pick.to_vec();
                objects.retain(|id| options.contains(id));
                if objects.is_empty() {
                    objects.extend(options.first());
                }
                objects.truncate(usize::from(max));
                (player, PlayerAction::ChooseObjects { objects })
            }
            Pending::ChooseTargets {
                player, options, ..
            } => {
                let mut objects = pick.to_vec();
                objects.retain(|id| options.contains(id));
                let players = Vec::new();
                (player, PlayerAction::ChooseTargets { objects, players })
            }
            Pending::Arrange {
                player,
                cards,
                piles,
                ..
            } => {
                let mut answer = vec![vec![]; piles.len()];
                answer[0] = cards;
                (player, PlayerAction::Arrange { piles: answer })
            }
            other => panic!("nothing here asks {other:?}"),
        };
        e.apply(player, action).expect("the answer was offered");
    }
    panic!("still asking: {:?}", e.pending());
}

/// Casts `id` from the graveyard for its flashback cost with `x`, paid with
/// `price`, and plays it out, picking of `pick`. Returns the largest X and the
/// cards offered for the price.
#[track_caller]
fn flash_back(
    e: &mut Game,
    id: ObjectId,
    x: u32,
    price: &[ObjectId],
    pick: &[ObjectId],
) -> (u32, Vec<ObjectId>) {
    e.apply(P0, PlayerAction::CastSpell { card: id }).unwrap();
    let mut most = 0;
    let mut offered = Vec::new();
    let mut unpaid = price.iter().copied();
    for _ in 0..8 {
        let action = match e.pending().clone() {
            Pending::Priority { .. } => break,
            Pending::ChooseCastMode { .. } => {
                PlayerAction::ChooseMode(choose_cast_kind(e, CastModeKind::Flashback))
            }
            Pending::ChooseNumber { max, .. } => {
                most = max;
                PlayerAction::ChooseNumber(x)
            }
            // One card of the price after the other.
            Pending::ChooseCards { options, .. } => {
                if offered.is_empty() {
                    offered = options;
                }
                PlayerAction::ChooseObjects {
                    objects: unpaid.next().into_iter().collect(),
                }
            }
            other => panic!("nothing in this cost asks {other:?}"),
        };
        e.apply(P0, action).expect("the answer was offered");
    }
    play(e, true, pick);
    (most, offered)
}

/// Who shuffled since the journal had `from` entries, in order.
fn shuffled(e: &Game, from: usize) -> Vec<PlayerId> {
    e.state().journal.entries()[from..]
        .iter()
        .filter_map(|entry| match entry.event {
            GameEvent::Shuffled { player, .. } => Some(player),
            _ => None,
        })
        .collect()
}

fn journal(e: &Game) -> usize {
    e.state().journal.entries().len()
}

/// The permanents `seat` controls that are `card`.
fn all(e: &Game, seat: PlayerId, card: CardIndex) -> Vec<ObjectId> {
    let field = e.state().zones.list(ZoneLocation::Battlefield);
    let mut found = field.clone();
    found.retain(|id| {
        e.state()
            .object(*id)
            .is_some_and(|o| o.controller == seat && o.card.is_some_and(|c| c.index == card))
    });
    found
}

/// Chandra's Flame Wave: "deals 2 damage to target player and each creature
/// that player controls. Search your library and/or graveyard for a card named
/// Chandra, Flame's Fury, reveal it, and put it into your hand. If you search
/// your library this way, shuffle." The search is no offer; "and/or" is the one
/// question, whether the library is searched too.
#[test]
fn chandra_s_flame_wave_burns_and_asks_only_where_to_search() {
    let (wave, chandra) = (index::CHANDRA_S_FLAME_WAVE, index::CHANDRA_FLAME_S_FURY);
    for buried in [false, true] {
        let theirs = [index::GRIZZLY_BEARS, index::HILL_GIANT];
        let hand = [wave, chandra];
        let mut e = lk::game_now(SEED, &[index::GRIZZLY_BEARS], &theirs, &hand, &[]);
        let mine = lk::obj(&e, P0, index::GRIZZLY_BEARS);
        let [bears, giant] = theirs.map(|card| lk::obj(&e, P1, card));
        let sought = if buried {
            lk::into_graveyard(&mut e, P0, chandra)
        } else {
            lk::put_on_top(&mut e, P0, chandra)
        };
        let from = journal(&e);
        lk::float(&mut e, P0, &[(ManaColor::Red, 5)]);
        lk::announce(&mut e, P0, wave, 0, 0, &[], &[P1]);
        let asked = play(&mut e, !buried, &[sought]);
        assert_eq!(asked, [YesNoPrompt::SearchLibrary]);
        assert_eq!((lk::life(&e, P0), lk::life(&e, P1)), (20, 18));
        assert_eq!(lk::zone_of(&e, bears), Zone::Graveyard);
        assert_eq!(lk::damage_on(&e, giant), 2);
        assert_eq!(lk::damage_on(&e, mine), 0);
        assert_eq!(lk::zone_of(&e, sought), Zone::Hand);
        let who: &[PlayerId] = if buried { &[] } else { &[P0] };
        assert_eq!(shuffled(&e, from), who);
    }
}

/// Wave of Vitriol: "Each player sacrifices all artifacts, enchantments, and
/// nonbasic lands they control. For each land sacrificed this way, its
/// controller may search their library for a basic land card and put it onto
/// the battlefield tapped. Then each player who searched their library this way
/// shuffles."
#[test]
fn wave_of_vitriol_replaces_lands_and_shuffles_once_each() {
    let wave = index::WAVE_OF_VITRIOL;
    let mine = [
        index::SOL_RING,
        index::GLORIOUS_ANTHEM,
        index::KARPLUSAN_FOREST,
        index::FOREST,
        index::GRIZZLY_BEARS,
    ];
    let theirs = [
        index::KARPLUSAN_FOREST,
        index::KARPLUSAN_FOREST,
        index::ORNITHOPTER,
        index::HILL_GIANT,
    ];
    for yes in [true, false] {
        let mut e = lk::game_now(SEED, &mine, &theirs, &[wave], &[]);
        let kept = lk::obj(&e, P0, index::FOREST);
        let from = journal(&e);
        lk::float(&mut e, P0, &[(ManaColor::Green, 7)]);
        cast_with_floating(&mut e, P0, wave);
        assert_eq!(
            play(&mut e, yes, &[]).len(),
            3,
            "once for each nonbasic land"
        );
        for gone in [
            index::SOL_RING,
            index::GLORIOUS_ANTHEM,
            index::KARPLUSAN_FOREST,
            index::ORNITHOPTER,
        ] {
            assert!(all(&e, P0, gone).is_empty() && all(&e, P1, gone).is_empty());
        }
        assert_eq!(all(&e, P0, index::GRIZZLY_BEARS).len(), 1);
        assert_eq!(all(&e, P1, index::HILL_GIANT).len(), 1);
        let mut found = all(&e, P0, index::FOREST);
        found.retain(|id| *id != kept);
        assert!(!lk::tapped(&e, kept));
        let theirs = all(&e, P1, index::FOREST);
        assert!(found.iter().chain(&theirs).all(|id| lk::tapped(&e, *id)));
        let (lands, who): ((usize, usize), &[PlayerId]) = if yes {
            ((1, 2), &[P0, P1])
        } else {
            ((0, 0), &[])
        };
        assert_eq!((found.len(), theirs.len()), lands);
        assert_eq!(shuffled(&e, from), who);
    }
}

/// Kinzu of the Bleak Coven: "Whenever another nontoken creature you control
/// dies, you may pay 2 life and exile it. If you do, create a token that's a
/// copy of that creature, except it's 1/1 and has toxic 1." What died is a
/// Clone of a Hill Giant.
#[test]
fn kinzu_copies_the_creature_and_not_its_card() {
    for pays in [true, false] {
        let mine = [index::KINZU_OF_THE_BLEAK_COVEN];
        let mut e = lk::game_now(SEED, &mine, &[index::HILL_GIANT], &[index::CLONE], &[]);
        let giant = lk::obj(&e, P1, index::HILL_GIANT);
        lk::float(&mut e, P0, &[(ManaColor::Blue, 4)]);
        cast_with_floating(&mut e, P0, index::CLONE);
        play(&mut e, true, &[giant]);
        let clone = lk::obj(&e, P0, index::CLONE);
        assert_eq!(pt(&e, clone), (3, 3));
        baylee_engine::sba::destroy(e.dev_state_mut(P0).unwrap(), clone);
        e.apply(P0, PlayerAction::PassPriority).unwrap();
        assert_eq!(play(&mut e, pays, &[]).len(), 1, "one question");
        let zone = if pays { Zone::Exile } else { Zone::Graveyard };
        assert_eq!(lk::zone_of(&e, clone), zone);
        assert_eq!(lk::life(&e, P0), if pays { 18 } else { 20 });
        let tokens = tokens_of(&e, P0);
        if !pays {
            assert!(tokens.is_empty());
            continue;
        }
        assert_eq!(lk::token_names(&e, P0), ["Hill Giant"]);
        let token = tokens[0];
        assert_eq!(pt(&e, token), (1, 1));

        lk::next_main(&mut e, P0);
        lk::attack(&mut e, &[token]);
        lk::block(&mut e, &[]);
        lk::through_combat(&mut e);
        assert_eq!(lk::life(&e, P1), 19);
        assert_eq!(e.state().players[1].poison, 1, "toxic 1");

        baylee_engine::sba::destroy(e.dev_state_mut(P0).unwrap(), token);
        e.apply(P0, PlayerAction::PassPriority).unwrap();
        let asked = play(&mut e, true, &[]);
        assert!(asked.is_empty(), "a token is no nontoken creature");
    }
}

/// "Whenever another nontoken creature you control dies": neither an
/// opponent's creature nor Kinzu itself asks anything.
#[test]
fn kinzu_asks_only_for_another_creature_of_yours() {
    let kinzu = index::KINZU_OF_THE_BLEAK_COVEN;
    for (seat, card) in [(P1, index::HILL_GIANT), (P0, kinzu)] {
        let mut e = lk::game_now(SEED, &[kinzu], &[index::HILL_GIANT], &[], &[]);
        let dies = lk::obj(&e, seat, card);
        baylee_engine::sba::destroy(e.dev_state_mut(P0).unwrap(), dies);
        e.apply(P0, PlayerAction::PassPriority).unwrap();
        assert!(play(&mut e, true, &[]).is_empty(), "{seat:?}");
        assert_eq!(lk::zone_of(&e, dies), Zone::Graveyard);
        assert_eq!(lk::life(&e, P0), 20);
    }
}

/// Case of the Gateway Express: "When this Case enters, choose target creature
/// you don't control. Each creature you control deals 1 damage to that
/// creature. To solve: three or more creatures attacked this turn. Solved:
/// creatures you control get +1/+0."
#[test]
fn case_of_the_gateway_express_counts_three_attackers() {
    let case = index::CASE_OF_THE_GATEWAY_EXPRESS;
    for attackers in [3, 2] {
        let mine = [index::GRIZZLY_BEARS; 3];
        let theirs = [index::HILL_GIANT, index::ORNITHOPTER];
        let mut e = lk::game_now(SEED, &mine, &theirs, &[case], &[]);
        let giant = lk::obj(&e, P1, index::HILL_GIANT);
        let bears = all(&e, P0, index::GRIZZLY_BEARS);
        lk::float(&mut e, P0, &[(ManaColor::White, 2)]);
        cast_with_floating(&mut e, P0, case);
        let offered = pass_until_targets(&mut e, P0);
        assert_eq!(offered.len(), 2, "only what you don't control");
        assert!(offered.contains(&giant) && bears.iter().all(|b| !offered.contains(b)));
        lk::aim(&mut e, &[giant], &[]);
        lk::settle(&mut e);
        assert_eq!(lk::zone_of(&e, giant), Zone::Graveyard, "one from each");
        lk::attack(&mut e, &bears[..attackers]);
        lk::block(&mut e, &[]);
        assert_eq!(pt(&e, bears[0]), (2, 2), "not solved in combat");
        pass_until(&mut e, |e| e.state().turn.active == P1);
        let power = if attackers == 3 { 3 } else { 2 };
        assert_eq!(pt(&e, bears[0]), (power, 2), "{attackers} attacked");
    }
}

/// Firecat Blitz: "Create X 1/1 red Elemental Cat creature tokens with haste.
/// Exile them at the beginning of the next end step. Flashback: {R}{R},
/// Sacrifice X Mountains."
#[test]
fn firecat_blitz_makes_cats_for_a_turn() {
    let blitz = index::FIRECAT_BLITZ;
    let lands = [
        index::MOUNTAIN,
        index::MOUNTAIN,
        index::MOUNTAIN,
        index::FOREST,
    ];
    let cats = |e: &mut Game, number: usize| {
        let tokens = tokens_of(e, P0);
        assert_eq!(tokens.len(), number);
        for id in tokens {
            assert_eq!(pt(e, id), (1, 1));
            assert!(keywords(e, id).contains(KeywordSet::HASTE));
        }
        pass_until(e, |e| e.state().turn.active == P1);
        assert!(tokens_of(e, P0).is_empty(), "exiled at the end step");
    };

    let mut e = lk::game_now(SEED, &lands, &[], &[blitz], &[]);
    lk::float(&mut e, P0, &[(ManaColor::Red, 4)]);
    lk::cast_modal(&mut e, P0, blitz, 0, 2, &[], &[]);
    assert_eq!(all(&e, P0, index::MOUNTAIN).len(), 3, "no Mountain is paid");
    assert!(in_graveyard(&e, P0, blitz).is_some());
    cats(&mut e, 2);

    let mut e = lk::game_now(SEED, &lands, &[], &[blitz], &[]);
    let card = lk::into_graveyard(&mut e, P0, blitz);
    let mountains = all(&e, P0, index::MOUNTAIN);
    lk::float(&mut e, P0, &[(ManaColor::Red, 2)]);
    let (most, offered) = flash_back(&mut e, card, 2, &mountains[..2], &[]);
    assert_eq!(most, 3, "three Mountains to sacrifice");
    assert_eq!(offered, mountains, "and no Forest");
    assert_eq!(all(&e, P0, index::MOUNTAIN), mountains[2..]);
    assert_eq!(lk::zone_of(&e, card), Zone::Exile);
    cats(&mut e, 2);
}

/// Flash of Insight: "Look at the top X cards of your library. Put one of them
/// into your hand and the rest on the bottom of your library in any order.
/// Flashback: {1}{U}, Exile X blue cards from your graveyard. You can't exile
/// Flash of Insight to pay for its own flashback cost."
#[test]
fn flash_of_insight_takes_one_of_x() {
    let flash = index::FLASH_OF_INSIGHT;
    let top = [index::SOL_RING, index::ORNITHOPTER, index::HILL_GIANT];
    let found = |e: &Game, laid: &[ObjectId; 3], looked: usize| {
        // The last laid lies on top.
        let [below, .., first] = *laid;
        assert_eq!(lk::zone_of(e, first), Zone::Hand);
        assert_eq!(lk::zone_of(e, below), Zone::Library);
        let next = lk::top_of(e, P0, 1)[0];
        assert_eq!(next == below, looked == 2, "the rest is on the bottom");
        assert_ne!(next, laid[1]);
    };

    let hand = [&[flash][..], &top].concat();
    let mut e = lk::game_now(SEED, &[], &[], &hand, &[]);
    let laid = top.map(|card| lk::put_on_top(&mut e, P0, card));
    lk::float(&mut e, P0, &[(ManaColor::Blue, 5)]);
    lk::announce(&mut e, P0, flash, 0, 3, &[], &[]);
    play(&mut e, true, &[laid[2]]);
    found(&e, &laid, 3);
    assert!(in_graveyard(&e, P0, flash).is_some());

    let buried = [index::CLONE, index::COUNTERSPELL, index::GRIZZLY_BEARS];
    let hand = [&[flash][..], &top, &buried].concat();
    let mut e = lk::game_now(SEED, &[], &[], &hand, &[]);
    let laid = top.map(|card| lk::put_on_top(&mut e, P0, card));
    let card = lk::into_graveyard(&mut e, P0, flash);
    let [clone, counterspell, bears] = buried.map(|card| lk::into_graveyard(&mut e, P0, card));
    lk::float(&mut e, P0, &[(ManaColor::Blue, 2)]);
    let (most, mut offered) = flash_back(&mut e, card, 2, &[clone, counterspell], &[laid[2]]);
    offered.sort();
    let mut blue = [clone, counterspell];
    blue.sort();
    assert_eq!(most, 2, "two blue cards beside the spell itself");
    assert_eq!(offered, blue);
    for gone in [card, clone, counterspell] {
        assert_eq!(lk::zone_of(&e, gone), Zone::Exile);
    }
    assert_eq!(lk::zone_of(&e, bears), Zone::Graveyard);
    found(&e, &laid, 2);
}
