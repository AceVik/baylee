//! `cards/sorceries/mv_4/pack_hunt.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_core::preset::RULES_REVISION;
use baylee_engine::event::GameEvent;

fn pack_hunt() -> CardIndex {
    card_index("3ee41993-9d14-43a8-bf92-433c4f3aab01")
}

/// Pack Hunt cast by player 0 at `target`, a creature of player 1's, with
/// `library` put on top of player 0's Forests; stops at the search.
fn hunt(target: CardIndex, library: &[CardIndex]) -> (Engine<RegistryLookup>, Vec<ObjectId>) {
    let mut hand = vec![pack_hunt()];
    hand.extend_from_slice(library);
    let mut e = lk::game_now(SEED, &[], &[target], &hand, &[]);
    let cards = library
        .iter()
        .map(|c| hand_to_library_top(&mut e, lk::P0, *c))
        .collect();
    e.refresh_offer();
    let quarry = lk::obj(&e, lk::P1, target);
    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 4)]);
    cast_with_floating(&mut e, lk::P0, pack_hunt());
    lk::aim(&mut e, &[quarry], &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    (e, cards)
}

/// "Search your library for up to three cards with the same name as target
/// creature, reveal them, put them into your hand, then shuffle." Four Ogres
/// are there and three may be taken, or fewer; the Hill Giant has another
/// name.
#[test]
fn pack_hunt_finds_up_to_three_cards_of_the_creatures_name() {
    let ogres = [gray_ogre(); 4];
    let mut library = ogres.to_vec();
    library.push(index::HILL_GIANT);
    for n in [3_usize, 1, 0] {
        let (mut e, cards) = hunt(gray_ogre(), &library);
        let Pending::ChooseCards {
            player,
            options,
            min,
            max,
            prompt,
            ..
        } = e.pending().clone()
        else {
            unreachable!()
        };
        assert_eq!(prompt, ChoicePrompt::SearchLibrary);
        assert_eq!((player, min, max), (lk::P0, 0, 3), "up to three");
        assert!(options.len() == 4 && cards[..4].iter().all(|c| options.contains(c)));
        let size = library_size(&e, lk::P0);
        let before = e.state().journal.entries().len();
        e.apply(
            lk::P0,
            PlayerAction::ChooseObjects {
                objects: cards[..n].to_vec(),
            },
        )
        .unwrap();
        lk::settle(&mut e);
        assert!(cards[..n].iter().all(|c| lk::zone_of(&e, *c) == Zone::Hand));
        assert!(
            cards[n..]
                .iter()
                .all(|c| lk::zone_of(&e, *c) == Zone::Library)
        );
        assert_eq!(library_size(&e, lk::P0), size - n);
        assert_eq!(lk::cards_in_hand(&e, lk::P0), n);
        assert_ne!(
            e.state().zones.list(ZoneLocation::Library(lk::P0)).last(),
            Some(&cards[4]),
            "shuffled: the Giant was on top"
        );

        // In the printed order: revealed, put into the hand, then shuffled.
        let events = &e.state().journal.entries()[before..];
        let shuffles: Vec<usize> = (0..events.len())
            .filter(|&i| {
                matches!(
                    events[i].event,
                    GameEvent::Shuffled {
                        player: lk::P0,
                        zone: Zone::Library
                    }
                )
            })
            .collect();
        assert_eq!(shuffles.len(), 1, "one shuffle");
        for card in &cards[..n] {
            let revealed = events.iter().position(|x| {
                matches!(&x.event, GameEvent::Revealed { player: lk::P0, cards } if cards.contains(card))
            });
            let moved = events.iter().position(|x| {
                matches!(&x.event, GameEvent::ZoneChanged { object, to: Zone::Hand, .. } if object == card)
            });
            let (revealed, moved) = (revealed.expect("revealed"), moved.expect("into the hand"));
            assert!(revealed < moved, "revealed on the way to the hand");
            assert!(moved < shuffles[0], "in the hand before the shuffle");
        }
    }
}

/// A commander found this way would go to the hand, so its owner is asked
/// about the command zone (CR 903.9b), before the library is shuffled.
#[test]
fn pack_hunt_asks_about_a_commander_it_finds() {
    for command in [true, false] {
        let legend = index::ISAMARU_HOUND_OF_KONDA;
        let mut e = Duel::new(SEED, forest())
            .battlefield(1, &[legend])
            .hand(0, &[pack_hunt()])
            .commander(0, &[legend])
            .house_rules(baylee_core::preset::HouseRules {
                rules_revision: RULES_REVISION,
                ..baylee_core::preset::HouseRules::default()
            })
            .start();
        keep_mulligans(&mut e);
        reach_main_phase(&mut e, lk::P0);
        let general = e.state().zones.list(ZoneLocation::Command(lk::P0))[0];
        e.dev_state_mut(lk::P0)
            .unwrap()
            .move_object(
                general,
                ZoneLocation::Library(lk::P0),
                baylee_engine::zone::ZonePosition::Top,
                baylee_engine::event::Cause::Setup,
            )
            .unwrap();
        e.refresh_offer();
        let quarry = lk::obj(&e, lk::P1, legend);
        lk::float(&mut e, lk::P0, &[(ManaColor::Green, 4)]);
        cast_with_floating(&mut e, lk::P0, pack_hunt());
        lk::aim(&mut e, &[quarry], &[]);
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseCards { .. })
        });
        e.apply(
            lk::P0,
            PlayerAction::ChooseObjects {
                objects: vec![general],
            },
        )
        .unwrap();
        assert_eq!(lk::until_asked(&mut e), lk::P0, "its owner");
        lk::yes_no(&mut e, command);
        lk::settle(&mut e);
        let zone = if command { Zone::Command } else { Zone::Hand };
        assert_eq!(lk::zone_of(&e, general), zone);
    }
}

/// Below revision 6 the card was a stub and searched for nothing.
#[test]
fn pack_hunt_did_nothing_before() {
    let old = lk::game_at(5, SEED, &[], &[gray_ogre()], &[pack_hunt()], &[]);
    assert!(baylee_cards::by_index_at(pack_hunt(), 5).is_some_and(|c| c.abilities.is_empty()));
    assert!(in_hand(&old, lk::P0, pack_hunt()).is_some());
}
