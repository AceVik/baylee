//! Limited Commander tables use the same command zone and tax as ordinary
//! Commander, with progression-specific sizes and starting life.

use super::{
    Blocks, Entrant, NoLoopDetection, PlayerId, Session, opponents, player, scenario, table,
};
use baylee_cards::{decks, dsl::Coverage, formats, print_rules};
use baylee_core::{
    color::{Color, ColorSet},
    preset::FormatId,
};
use baylee_engine::{casting::commander_tax, zone::ZoneLocation};
use baylee_world_protocol::decks::{enemy_starter, expedition as ex};

fn hero(slot: u8, size: u8) -> Entrant {
    let mut hero = player(slot);
    hero.expedition = Some(ex::Permit::strongest(ex::min_level(size).unwrap()));
    hero.deck = ex::starter(slot, size).unwrap().to_vec();
    hero.opening.scry = 1;
    hero
}

#[test]
fn expedition_catalogue_matches_the_compiled_registry() {
    let mut seen = std::collections::BTreeSet::new();
    for (index, &name) in ex::CARDS.iter().enumerate() {
        let card = decks::by_name(name).unwrap_or_else(|| panic!("missing {name}"));
        assert!(seen.insert(card), "duplicate {name}");
        let definition = baylee_cards::by_index(card).unwrap();
        assert!(
            matches!(
                definition.coverage,
                Coverage::Implemented | Coverage::Generated
            ),
            "{name}"
        );
        assert!(print_rules::reference(card).is_some(), "{name}");
        print_rules::validate_choices(card, baylee_core::card_metadata::DeckChoices::default())
            .unwrap();
        let mut assigned = false;
        for (slot, color) in [(0, Color::Green), (1, Color::White), (2, Color::Blue)] {
            if ex::in_identity(slot, index) {
                assert!(
                    definition
                        .color_identity
                        .difference(ColorSet::of(color))
                        .is_empty(),
                    "{name}"
                );
                assigned = true;
            }
            if index == usize::from(ex::commander(slot).unwrap()) {
                assert!(decks::leader_of(card).unwrap().eligible_alone, "{name}");
                assert_eq!(formats::identity(card), Some(ColorSet::of(color)), "{name}");
            }
        }
        assert!(assigned, "{name}");
    }
}

#[test]
fn every_expedition_size_and_slot_gets_a_real_commander_and_matched_foe() {
    for size in ex::SIZES {
        for slot in 0..3 {
            let (preset, _) = table(&[hero(slot, size)], 1, 7, 60, &Blocks::default()).unwrap();
            assert_eq!(preset.format, FormatId::Commander);
            let session = Session::<NoLoopDetection>::with_detection(&preset).unwrap();
            let mut state = session.state().clone();
            assert_eq!(state.format, FormatId::Commander);
            assert_eq!(state.players[0].starting_life, 5);
            assert_eq!(state.players[1].starting_life, 8);
            for (i, starter) in [slot, enemy_starter(1, slot).unwrap()]
                .into_iter()
                .enumerate()
            {
                let seat = PlayerId::new(i as u8);
                let card = ex::CARDS[usize::from(ex::commander(starter).unwrap())];
                let commander = decks::by_name(card).unwrap();
                let spec = &preset.seats[i];
                assert_eq!(spec.commanders.len(), 1);
                assert_eq!(spec.commanders[0].card, commander);
                assert!(spec.commanders[0].rule_print.is_some());
                assert_eq!(spec.deck.len(), usize::from(size) - 1);
                assert!(
                    spec.deck
                        .iter()
                        .all(|c| c.card != commander && c.rule_print.is_some())
                );
                let id = state.commanders[i][0].object;
                assert_eq!(
                    state.zones.list(ZoneLocation::Command(seat)).as_slice(),
                    &[id]
                );
                assert_eq!(
                    state.commander_colors(seat),
                    formats::identity(commander).unwrap()
                );
                assert_eq!(commander_tax(&state, seat, id), 0);
                state.commanders[i][0].casts = 1;
                assert_eq!(commander_tax(&state, seat, id), 2);
            }
        }
    }
}

#[test]
fn a_party_can_mix_sizes_and_slots_but_not_formats() {
    let mut players = [hero(0, 40), hero(1, 60), hero(2, 80), hero(1, 100)];
    let (preset, _) = table(&players, 2, 19, 60, &Blocks::default()).unwrap();
    for (hero, foe) in preset.seats[..4].iter().zip(&preset.seats[4..]) {
        assert_eq!(hero.deck.len(), foe.deck.len());
        assert_eq!(foe.commanders.len(), 1);
    }
    assert!(Session::<NoLoopDetection>::with_detection(&preset).is_some());
    players[2] = player(2);
    assert!(table(&players, 2, 19, 60, &Blocks::default()).is_err());
}

#[test]
fn each_reinforcement_matches_a_hero_in_rotation_before_opening_effects() {
    let mut party = [hero(0, 40), hero(1, 60), hero(2, 80), hero(0, 100)];
    party[0].opening.permanent = Some(2);
    let mut house = opponents(4, 0);
    for (foe, tier) in house.iter_mut().zip([1, 2, 0, 2]) {
        foe.tier = tier;
    }
    for humans in 1..=party.len() {
        for enemies in 1..=house.len() {
            let (preset, seats) = scenario::table(
                &party[..humans],
                &house[..enemies],
                19,
                60,
                &Blocks::default(),
            )
            .unwrap();
            let session = Session::<NoLoopDetection>::with_detection(&preset).unwrap();
            assert_eq!(session.seat_count(), humans + enemies);
            assert_eq!(seats.len(), humans + enemies);
            assert_eq!(preset.seats[0].deck.len(), 38);
            for (i, foe) in house[..enemies].iter().enumerate() {
                let hero = &party[i % humans];
                let slot = enemy_starter(foe.tier, hero.starter).unwrap();
                let leader = ex::CARDS[usize::from(ex::commander(slot).unwrap())];
                let opponent = &preset.seats[humans + i];
                assert_eq!(opponent.team, Some(1));
                assert_eq!(opponent.commanders.len(), 1);
                assert_eq!(opponent.commanders[0].card, decks::by_name(leader).unwrap());
                assert_eq!(
                    opponent.deck.len() + 1,
                    usize::from(ex::size(&hero.deck).unwrap())
                );
            }
        }
    }
}

#[test]
fn commander_size_color_and_ownership_are_checked_before_start() {
    let reject = |hero| assert!(table(&[hero], 0, 23, 60, &Blocks::default()).is_err());
    let legal = hero(0, 40);
    let leader = usize::from(ex::commander(0).unwrap());
    let basic = usize::from(ex::basic(0).unwrap());
    let mut player = legal.clone();
    player.deck.pop();
    reject(player);
    let mut player = legal.clone();
    player.deck[leader] = 0;
    player.deck[basic] += 1;
    reject(player);
    for index in [
        leader,
        usize::from(ex::basic(1).unwrap()),
        usize::from(ex::BANNED[0]),
    ] {
        let mut player = legal.clone();
        player.deck[index] += 1;
        player.deck[basic] -= 1;
        reject(player);
    }
    let mut oversized = hero(0, 100);
    oversized.expedition = legal.expedition;
    reject(oversized);
    let mut malformed = legal;
    malformed.cards = vec![255];
    reject(malformed);
}

#[test]
fn an_earned_exception_allows_the_real_copies_only_while_active() {
    let mut hero = hero(0, 80);
    let elves = 2;
    assert_eq!(ex::CARDS[elves], "Llanowar Elves");
    let forest = usize::from(ex::basic(0).unwrap());
    hero.deck[forest] -= 2;
    hero.deck[elves] += 2;
    hero.opening.permanent = Some(elves as u8);
    let (preset, _) = table(std::slice::from_ref(&hero), 2, 13, 60, &Blocks::default()).unwrap();
    let spec = &preset.seats[0];
    let card = decks::by_name(ex::CARDS[elves]).unwrap();
    assert_eq!(spec.deck.iter().filter(|copy| copy.card == card).count(), 2);
    assert_eq!(spec.starting_battlefield[0].card, card);
    assert_eq!(preset.seats[1].deck.len(), 79);
    assert!(Session::<NoLoopDetection>::with_detection(&preset).is_some());

    hero.expedition = Some(ex::Permit {
        level: 25,
        extras: 1,
        triples: false,
    });
    assert!(table(&[hero], 2, 13, 60, &Blocks::default()).is_err());
}

#[test]
fn practice_seats_only_the_two_adventurers_on_opposite_sides() {
    let mut players = [hero(2, 60), hero(1, 40)];
    players[0].life = 3;
    players[1].life = 7;
    let launch = |players: &[Entrant]| scenario::practice(players, 19, 60, &Blocks::default());
    let (preset, seats) = launch(&players).unwrap();
    assert_eq!(seats.len(), 2);
    assert_eq!(preset.seats.len(), 2);
    for (i, seat) in seats.iter().enumerate() {
        assert_eq!(seat.kind, super::SeatKind::Human);
        assert!(seat.ai.is_none());
        assert_eq!(seat.team, Some(i as u8));
        assert_eq!(preset.seats[i].team, seat.team);
        assert_eq!(preset.seats[i].controller, super::SeatController::Open);
        assert_eq!(
            preset.seats[i].starting_life,
            Some(i32::from(players[i].life))
        );
    }
    assert!(Session::<NoLoopDetection>::with_detection(&preset).is_some());
    assert!(launch(&players[..1]).is_err());
    assert!(launch(&[players[0].clone(), players[0].clone()]).is_err());
    players[1].deck.clear();
    assert!(launch(&players).is_err());
}

#[test]
fn card_blocks_cover_the_command_zone() {
    let name = ex::CARDS[usize::from(ex::commander(0).unwrap())];
    let blocks = Blocks::default();
    blocks.set(vec![crate::blocks::Block {
        index: decks::by_name(name).unwrap().get(),
        name: name.into(),
        reason: "testing".into(),
        until: None,
    }]);
    assert!(table(&[hero(0, 40)], 1, 1, 60, &blocks).is_err());
    // Only the last NPC has the blocked green commander.
    let players = [hero(1, 40)];
    let mut house = opponents(2, 2);
    house[1].tier = 1;
    assert!(scenario::table(&players, &house[..1], 1, 60, &blocks).is_ok());
    assert!(scenario::table(&players, &house, 1, 60, &blocks).is_err());
}

/// The realm deals out copies by its own rules: a starter's list, four of an
/// earned card, a shared allowance of duplicates. A card that prints a number
/// of its own needs a rule there before it joins either list.
#[test]
fn no_card_of_the_realm_prints_its_own_number_of_copies() {
    use baylee_cards::formats::{Shape, copy_limit, is_basic_land};
    for &name in baylee_world_protocol::decks::CARDS.iter().chain(&ex::CARDS) {
        let card = baylee_cards::decks::by_name(name).expect(name);
        if !is_basic_land(card) {
            assert_eq!(copy_limit(Shape::Constructed, card), Some(4), "{name}");
        }
    }
}
