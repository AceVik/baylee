//! Scarlet Witch, Chaotic Avenger (MSC), played.

use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, zones2_kit as kit};
use baylee_core::generated::index;

/// "Flying. Whenever Scarlet Witch deals combat damage to a player, look at the
/// top two cards of your library, then exile them face down. Then you may cast a
/// Hero or noncreature spell from among cards exiled with Scarlet Witch without
/// paying its mana cost."
#[test]
fn scarlet_witch_casts_a_hero_or_a_noncreature_spell_she_exiled() {
    let hero = index::BLACK_WIDOW_SUPER_SPY;
    let hand = [index::DIVINATION, index::GRIZZLY_BEARS, hero];
    let witch = index::SCARLET_WITCH_CHAOTIC_AVENGER;
    let mut e = kit::table_now(SEED, &[(&[witch], &hand), (&[], &[])]);
    let witch = lk::obj(&e, lk::P0, witch);
    assert!(keywords(&e, witch).contains(KeywordSet::FLYING));
    lk::next_main(&mut e, lk::P0);
    let sorcery = lk::put_on_top(&mut e, lk::P0, index::DIVINATION);
    let bears = lk::put_on_top(&mut e, lk::P0, index::GRIZZLY_BEARS);
    kit::hit(&mut e, &[witch]);
    let offer = kit::answer_offer(&mut e, false);
    assert_eq!(offer, (lk::P0, vec![sorcery]), "no creature but a Hero");
    kit::second_main(&mut e);
    for card in [sorcery, bears] {
        assert!(kit::hidden(&e, card));
        kit::only_mana(&mut e, lk::P0, &ManaColor::ALL.map(|color| (color, 5)));
        assert!(!kit::playable(&e, lk::P0, card), "only as she deals damage");
    }

    // The next time, what she exiled before is offered as well.
    lk::next_main(&mut e, lk::P0);
    let hero = lk::put_on_top(&mut e, lk::P0, hero);
    kit::hit(&mut e, &[witch]);
    let (asked, options) = lk::card_choice(&mut e);
    assert_eq!((asked, options.len()), (lk::P0, 2));
    assert!(options.contains(&sorcery) && options.contains(&hero));
    lk::choose(&mut e, &[hero]);
    kit::second_main(&mut e);
    assert_eq!(lk::zone_of(&e, hero), Zone::Battlefield, "for nothing");
    assert!(kit::hidden(&e, sorcery), "one spell");
}

/// "A Hero or noncreature spell" is the spell that is cast, not the front of
/// its card: Magik is a Hero and Darkchild on her back is none, Gandalf is
/// neither and his Adventure is a sorcery.
#[test]
fn scarlet_witch_casts_only_the_faces_that_qualify() {
    let hand = [index::MAGIK_ILLYANA_RASPUTIN, index::GANDALF_GOBLINS_BANE];
    let witch = index::SCARLET_WITCH_CHAOTIC_AVENGER;
    for take_magik in [true, false] {
        let mut e = kit::table_now(SEED, &[(&[witch], &hand), (&[], &[])]);
        let witch = lk::obj(&e, lk::P0, witch);
        lk::next_main(&mut e, lk::P0);
        let [magik, gandalf] = hand.map(|card| lk::put_on_top(&mut e, lk::P0, card));
        kit::hit(&mut e, &[witch]);
        let (asked, options) = lk::card_choice(&mut e);
        assert_eq!((asked, options.len()), (lk::P0, 2));
        assert!(options.contains(&magik) && options.contains(&gandalf));
        lk::choose(&mut e, &[if take_magik { magik } else { gandalf }]);
        let which = matches!(e.pending(), Pending::ChooseCastMode { .. });
        assert!(!which, "of either card only one face qualifies");
        kit::second_main(&mut e);
        if take_magik {
            assert_eq!(lk::zone_of(&e, magik), Zone::Battlefield);
            let magik = e.state().object(magik).expect("she was cast");
            assert_eq!(magik.face_index, 0, "Magik, not Darkchild");
            assert!(kit::hidden(&e, gandalf));
        } else {
            assert_eq!(lk::zone_of(&e, gandalf), Zone::Exile, "on an Adventure");
            assert!(!kit::hidden(&e, gandalf) && kit::hidden(&e, magik));
            let exiled = e.state().zones.list(ZoneLocation::Exile(lk::P0));
            assert_eq!(exiled.len(), 4, "Flameshape exiled two more");
        }
    }
}

/// Off the battlefield Grist, the Hunger Tide is a creature too, so it is no
/// noncreature spell, though nothing says so while it lies there face down.
#[test]
fn scarlet_witch_does_not_cast_a_planeswalker_that_is_a_creature_spell() {
    let grist = index::GRIST_THE_HUNGER_TIDE;
    let witch = index::SCARLET_WITCH_CHAOTIC_AVENGER;
    let hand = [index::DIVINATION, grist];
    let mut e = kit::table_now(SEED, &[(&[witch], &hand), (&[], &[])]);
    let witch = lk::obj(&e, lk::P0, witch);
    lk::next_main(&mut e, lk::P0);
    let [sorcery, grist] = hand.map(|card| lk::put_on_top(&mut e, lk::P0, card));
    kit::hit(&mut e, &[witch]);
    assert!(kit::hidden(&e, grist));
    assert_eq!(kit::answer_offer(&mut e, false), (lk::P0, vec![sorcery]));
}

/// The same question on another card, under the old rules and the new: with
/// Maskwood Nexus Grizzly Bears are an Ally card in exile as well, so Boiling
/// Rock Rioter's "Ally spell from among cards you own exiled with this
/// creature" is about them (CR 601.3e).
#[test]
fn a_creature_type_given_in_exile_counts_for_the_spell() {
    let board = [
        index::BOILING_ROCK_RIOTER,
        index::MASKWOOD_NEXUS,
        index::HILL_GIANT,
    ];
    for revision in [5, baylee_core::preset::RULES_REVISION] {
        let hand = [index::GRIZZLY_BEARS];
        let mut e = kit::table_at(revision, SEED, &[(&board, &hand), (&[], &[])]);
        lk::next_main(&mut e, lk::P0);
        let bears = lk::into_graveyard(&mut e, lk::P0, index::GRIZZLY_BEARS);
        let [rioter, giant] = [board[0], board[2]].map(|card| lk::obj(&e, lk::P0, card));
        activate(&mut e, lk::P0, board[0], 1);
        for _ in 0..2 {
            match e.pending() {
                Pending::ChooseCards { .. } => lk::choose(&mut e, &[giant]),
                Pending::ChooseTargets { .. } => lk::aim(&mut e, &[bears], &[]),
                _ => {}
            }
        }
        lk::settle(&mut e);
        assert!(lk::tapped(&e, giant), "an Ally as well");
        assert_eq!(lk::zone_of(&e, bears), Zone::Exile);

        kit::charge(&mut e, &[rioter]);
        kit::onward(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
        kit::only_mana(&mut e, lk::P0, &[(ManaColor::Green, 2)]);
        lk::yes_no(&mut e, true);
        let offer = kit::answer_offer(&mut e, true);
        assert_eq!(offer, (lk::P0, vec![bears]), "revision {revision}");
        kit::second_main(&mut e);
        assert_eq!(lk::zone_of(&e, bears), Zone::Battlefield);
    }
}
