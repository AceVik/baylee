//! `cards/sorceries/mv_4/replenish.rs`, played.
//!
//! Replenish (523ae937-5535-490d-96ea-07f331b5e5ad) — {3}{W} Sorcery:
//! "Return all enchantment cards from your graveyard to the battlefield.
//! (Auras with nothing to enchant remain in your graveyard.)"

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::aura_kit::{attached_to, choose_among, zone_now};
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;
use baylee_engine::choice::ChoicePrompt;

const NOW: u16 = baylee_core::preset::RULES_REVISION;

fn replenish() -> CardIndex {
    card_index("523ae937-5535-490d-96ea-07f331b5e5ad")
}

/// Player 0's main phase at `revision` with Replenish in hand, `graveyard`
/// put into their graveyard in that order, and Glorious Anthem in player 1's.
/// Returns the graveyard cards beside the game.
fn a_game(
    revision: u16,
    boards: [&[CardIndex]; 2],
    graveyard: &[CardIndex],
) -> (Engine<RegistryLookup>, Vec<ObjectId>) {
    let mut hand = vec![replenish()];
    hand.extend_from_slice(graveyard);
    let mut e = lk::game_at(
        revision,
        SEED,
        boards[0],
        boards[1],
        &hand,
        &[index::GLORIOUS_ANTHEM],
    );
    let cards = graveyard
        .iter()
        .map(|card| {
            let id = in_hand(&e, P0, *card).expect("the card is in hand");
            hand_to_graveyard(&mut e, P0, *card);
            id
        })
        .collect();
    hand_to_graveyard(&mut e, P1, index::GLORIOUS_ANTHEM);
    (e, cards)
}

/// Casts Replenish and lets it begin to resolve: the game then asks the first
/// Aura's question, or has returned everything.
fn resolve(e: &mut Engine<RegistryLookup>) {
    lk::float(e, P0, &[(ManaColor::White, 1), (ManaColor::Colorless, 3)]);
    cast_with_floating(e, P0, replenish());
    lk::pass_once(e);
    lk::pass_once(e);
}

/// The Aura whose host is being asked for.
#[track_caller]
fn asked_for(e: &Engine<RegistryLookup>) -> ObjectId {
    let Pending::ChooseCards {
        prompt: ChoicePrompt::NewHost { aura },
        min: 1,
        max: 1,
        ..
    } = e.pending()
    else {
        panic!("an Aura's host was expected, got {:?}", e.pending());
    };
    *aura
}

/// Two Auras and two other enchantments: each Aura asks for a host among both
/// players' creatures, nothing enters until both have one, and then all four
/// enter. The creature card stays, and so does the opponent's enchantment.
#[test]
fn every_enchantment_returns_and_each_aura_goes_where_its_controller_chooses() {
    let (mut e, cards) = a_game(
        NOW,
        [&[index::GRIZZLY_BEARS], &[index::HILL_GIANT]],
        &[
            index::HOLY_STRENGTH,
            index::GLORIOUS_ANTHEM,
            index::PACIFISM,
            index::FERVOR,
            index::ELVISH_WARRIOR,
        ],
    );
    let [strength, anthem, pacifism, fervor, warrior] = cards[..] else {
        unreachable!("five cards were put into the graveyard")
    };
    let bears = lk::obj(&e, P0, index::GRIZZLY_BEARS);
    let giant = lk::obj(&e, P1, index::HILL_GIANT);

    resolve(&mut e);
    let mut hosts = [(strength, bears), (pacifism, giant)].to_vec();
    while !hosts.is_empty() {
        for id in &cards {
            assert_eq!(
                zone_now(&e, *id),
                Zone::Graveyard,
                "no card enters before every Aura has its host (CR 303.4f)"
            );
        }
        let aura = asked_for(&e);
        let at = hosts
            .iter()
            .position(|(a, _)| *a == aura)
            .expect("each Aura asks once");
        let (_, host) = hosts.remove(at);
        let mut menu = choose_among(&mut e, P0, host);
        menu.sort_unstable();
        let mut creatures = vec![bears, giant];
        creatures.sort_unstable();
        assert_eq!(menu, creatures, "either creature, and nothing else");
    }
    lk::settle(&mut e);

    for id in [strength, anthem, pacifism, fervor] {
        assert_eq!(zone_now(&e, id), Zone::Battlefield);
        assert_eq!(e.state().object(id).unwrap().controller, P0);
    }
    assert_eq!(attached_to(&e, strength), Some(bears));
    assert_eq!(attached_to(&e, pacifism), Some(giant));
    assert_eq!(pt(&e, bears), (4, 5), "Anthem's +1/+1 and Holy Strength");
    assert_eq!(pt(&e, giant), (3, 3), "the opponent's creature");
    assert_eq!(zone_now(&e, warrior), Zone::Graveyard, "no enchantment");
    assert!(
        in_graveyard(&e, P1, index::GLORIOUS_ANTHEM).is_some(),
        "\"your graveyard\""
    );
}

/// Courser of Kruphix is an enchantment and a creature. It returns in the same
/// event as Holy Strength, so Holy Strength can't enchant it, and with nothing
/// else to enchant it stays in the graveyard unasked (CR 303.4f, 303.4g).
#[test]
fn an_aura_with_nothing_to_enchant_but_what_returns_with_it_stays() {
    for order in [
        [index::COURSER_OF_KRUPHIX, index::HOLY_STRENGTH],
        [index::HOLY_STRENGTH, index::COURSER_OF_KRUPHIX],
    ] {
        let (mut e, _) = a_game(NOW, [&[], &[]], &order);
        let strength = in_graveyard(&e, P0, index::HOLY_STRENGTH).unwrap();
        let version = e.state().object(strength).unwrap().version;
        resolve(&mut e);
        lk::settle(&mut e);

        let courser = lk::obj(&e, P0, index::COURSER_OF_KRUPHIX);
        assert_eq!(pt(&e, courser), (2, 4));
        let aura = e.state().object(strength).unwrap();
        assert_eq!(
            (aura.zone, aura.version, aura.attached_to),
            (Zone::Graveyard, version, None),
            "it never left the graveyard"
        );
    }
}

/// Eidolon of Blossoms draws a card whenever it or another enchantment its
/// controller controls enters. All four enter together, so it sees each of
/// them, wherever it lay in the graveyard (CR 603.6a).
#[test]
fn the_enchantments_enter_at_the_same_time() {
    for order in [
        [
            index::EIDOLON_OF_BLOSSOMS,
            index::HOLY_STRENGTH,
            index::GLORIOUS_ANTHEM,
            index::FERVOR,
        ],
        [
            index::FERVOR,
            index::GLORIOUS_ANTHEM,
            index::HOLY_STRENGTH,
            index::EIDOLON_OF_BLOSSOMS,
        ],
    ] {
        let (mut e, _) = a_game(NOW, [&[index::GRIZZLY_BEARS], &[]], &order);
        let bears = lk::obj(&e, P0, index::GRIZZLY_BEARS);
        resolve(&mut e);
        let before = e.state().zones.list(ZoneLocation::Hand(P0)).len();
        assert_eq!(
            choose_among(&mut e, P0, bears),
            [bears],
            "the Eidolon returning with it is no host"
        );
        lk::settle(&mut e);
        assert_eq!(
            e.state().zones.list(ZoneLocation::Hand(P0)).len() - before,
            4,
            "one card for the Eidolon and one for each of the other three"
        );
    }
}

/// Auras that enchant players: the controller picks any player for "Enchant
/// player", and only an opponent for "Enchant opponent". Curse of Death's Hold
/// gives each creature the enchanted player controls -1/-1.
#[test]
fn an_aura_that_enchants_a_player_asks_for_one() {
    for chosen in [P0, P1] {
        let (mut e, cards) = a_game(
            NOW,
            [&[index::HILL_GIANT], &[index::HILL_GIANT]],
            &[index::CURSE_OF_DEATH_S_HOLD, index::PSYCHIC_POSSESSION],
        );
        let [curse, possession] = cards[..] else {
            unreachable!("two cards were put into the graveyard")
        };
        resolve(&mut e);
        let mut offers = Vec::new();
        while let Pending::ChoosePlayer { player, options } = e.pending().clone() {
            assert_eq!(player, P0);
            assert_eq!(zone_now(&e, curse), Zone::Graveyard);
            let pick = if options.len() == 2 { chosen } else { P1 };
            offers.push(options);
            e.apply(P0, PlayerAction::ChoosePlayer(pick)).unwrap();
        }
        offers.sort_by_key(Vec::len);
        assert_eq!(offers, [vec![P1], vec![P0, P1]]);
        lk::settle(&mut e);

        for (id, host) in [(curse, chosen), (possession, P1)] {
            let aura = e.state().object(id).unwrap();
            assert_eq!(aura.zone, Zone::Battlefield);
            assert_eq!(aura.attached_player(), Some(host));
        }
        for (seat, size) in [
            (chosen, (2, 2)),
            (if chosen == P0 { P1 } else { P0 }, (3, 3)),
        ] {
            assert_eq!(pt(&e, lk::obj(&e, seat, index::HILL_GIANT)), size);
        }
    }
}

/// Animate Dead enchants a creature card in a graveyard: any of them, the
/// opponent's too, but not the enchantment creature returning with it.
#[test]
fn animate_dead_takes_a_creature_card_that_is_not_returning() {
    let (mut e, cards) = a_game(
        NOW,
        [&[], &[]],
        &[
            index::COURSER_OF_KRUPHIX,
            index::ANIMATE_DEAD,
            index::HILL_GIANT,
        ],
    );
    let [courser, animate, giant] = cards[..] else {
        unreachable!("three cards were put into the graveyard")
    };
    resolve(&mut e);
    assert_eq!(asked_for(&e), animate);
    assert_eq!(choose_among(&mut e, P0, giant), [giant]);
    lk::settle(&mut e);

    assert_eq!(zone_now(&e, courser), Zone::Battlefield);
    assert_eq!(zone_now(&e, giant), Zone::Battlefield);
    assert_eq!(attached_to(&e, animate), Some(giant));
    assert_eq!(pt(&e, giant), (2, 3), "\"enchanted creature gets -1/-0\"");
}

/// `COMPAT(rules_revision 5)`: below it Replenish left every Aura in the
/// graveyard and asked nothing, as every record from before the fix was
/// played.
#[test]
fn below_revision_5_every_aura_stays_in_the_graveyard() {
    for revision in [0, 4] {
        let (mut e, cards) = a_game(
            revision,
            [&[index::GRIZZLY_BEARS], &[]],
            &[index::GLORIOUS_ANTHEM, index::HOLY_STRENGTH],
        );
        resolve(&mut e);
        lk::settle(&mut e);
        assert_eq!(zone_now(&e, cards[0]), Zone::Battlefield);
        assert_eq!(zone_now(&e, cards[1]), Zone::Graveyard);
        assert_eq!(
            pt(&e, lk::obj(&e, P0, index::GRIZZLY_BEARS)),
            (3, 3),
            "Glorious Anthem alone"
        );
    }
}
