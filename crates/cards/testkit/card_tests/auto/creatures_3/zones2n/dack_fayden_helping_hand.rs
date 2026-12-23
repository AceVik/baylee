//! Dack Fayden, Helping Hand (FRC), played.

use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, zones2_kit as kit};
use baylee_core::generated::index;

/// "When Dack Fayden enters, reveal cards from the top of your library until you
/// reveal X creature cards, where X is the number of opponents you have. Put
/// those creature cards onto the battlefield, then shuffle. They're goaded for
/// the rest of the game. For each of those permanents, choose a different
/// opponent. Each opponent gains control of the permanent for which they were
/// chosen."
#[test]
fn dack_gives_each_opponent_a_goaded_creature() {
    let p2 = PlayerId::new(2);
    let hand = [
        index::DACK_FAYDEN_HELPING_HAND,
        index::HILL_GIANT,
        index::WALL_OF_AIR,
        index::DIVINATION,
        index::WALL_OF_SWORDS,
    ];
    let mut e = kit::table_now(SEED, &[(&[], &hand), (&[], &[]), (&[], &[])]);
    let library = kit::library(&e, lk::P0).len();
    let [giant, air, sorcery, swords] =
        [hand[1], hand[2], hand[3], hand[4]].map(|card| lk::put_on_top(&mut e, lk::P0, card));
    kit::cast_rich(&mut e, lk::P0, index::DACK_FAYDEN_HELPING_HAND);
    let mut chosen = vec![p2, lk::P1];
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChoosePlayer { .. })
    });
    while let Pending::ChoosePlayer { player, options } = e.pending().clone() {
        assert_eq!(player, lk::P0);
        assert!(!options.contains(&lk::P0));
        assert_eq!(options.len(), chosen.len(), "a different opponent");
        lk::aim_player(&mut e, chosen.remove(0));
    }
    lk::settle(&mut e);
    let controller = |e: &Engine<RegistryLookup>, id| {
        let object = e.state().object(id).expect("object exists");
        assert_eq!(object.zone, Zone::Battlefield);
        object.controller
    };
    let mut takers = [controller(&e, swords), controller(&e, air)];
    takers.sort();
    assert_eq!(takers, [lk::P1, p2]);
    for card in [giant, sorcery] {
        assert_eq!(lk::zone_of(&e, card), Zone::Library, "shuffled back");
    }
    assert_eq!(kit::library(&e, lk::P0).len(), library + 2);
    for _ in 0..2 {
        // Walls: they must attack and cannot, so the turns pass by themselves.
        for creature in [swords, air] {
            let goaders = baylee_engine::combat::goad::goaders_of(e.state(), creature);
            assert_eq!(goaders[..], [lk::P0], "for the rest of the game");
        }
        lk::next_main(&mut e, lk::P0);
    }
}

/// With no creature card in the library there is no permanent to give away,
/// and nobody is chosen for the cards that were only revealed.
#[test]
fn dack_finds_no_creature_and_asks_nothing() {
    let hand = [index::DACK_FAYDEN_HELPING_HAND, index::DIVINATION];
    let mut e = kit::table_now(SEED, &[(&[], &hand), (&[], &[]), (&[], &[])]);
    lk::put_on_top(&mut e, lk::P0, index::DIVINATION);
    let library = kit::library(&e, lk::P0).len();
    kit::cast_rich(&mut e, lk::P0, index::DACK_FAYDEN_HELPING_HAND);
    pass_until(&mut e, |e| {
        assert!(!matches!(e.pending(), Pending::ChoosePlayer { .. }));
        stack_is_empty(e) && on_battlefield(e, lk::P0, index::DACK_FAYDEN_HELPING_HAND).is_some()
    });
    let cards = kit::library(&e, lk::P0);
    assert_eq!(cards.len(), library, "shuffled back");
    for card in cards {
        let object = e.state().object(card).expect("object exists");
        assert_eq!(object.controller, lk::P0);
        let goaders = baylee_engine::combat::goad::goaders_of(e.state(), card);
        assert!(goaders.is_empty(), "it is no permanent");
    }
}
