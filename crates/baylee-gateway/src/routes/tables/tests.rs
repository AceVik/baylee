//! What a game is built from: the decks at the table, and what keeps one
//! from being built.

use super::*;
use crate::blocks::{Block, Blocks};
use crate::lobby::{LobbySeat, SeatKind};
use baylee_core::preset::SeatController;

mod modes;

fn deck(cards: &[&str], commanders: &[&str]) -> Deck {
    Deck {
        id: "deck".into(),
        account_id: "someone".into(),
        kind: "account".into(),
        name: "Deck".into(),
        format: "freeform".into(),
        description: None,
        origin: None,
        version: 1,
        cards: cards.iter().map(|c| (*c).to_owned()).collect(),
        sideboard: vec![],
        commanders: commanders.iter().map(|c| (*c).to_owned()).collect(),
        sleeve: None,
        playmat: None,
        updated_at: 0,
        offered: true,
    }
}

#[test]
fn the_house_plays_the_players_format_and_life() {
    let mut player = deck(&["60 Forest"], &[]);
    player.format = "standard".into();
    let house = super::house_seat(&player, "steady");
    assert_eq!(house.deck_format(), Some("standard"));
    assert_eq!(house.deck_name, player.name);
    let preset = ai_preset(&Blocks::default(), &player, 42).ok().unwrap();
    for seat in &preset.seats {
        assert!(seat.commanders.is_empty());
        assert_eq!(
            seat.starting_life
                .unwrap_or_else(|| preset.default_starting_life()),
            20
        );
    }
}

fn index(name: &str) -> baylee_core::ids::CardIndex {
    baylee_cards::decks::by_name(name).expect(name)
}

fn chair(seat: usize, kind: SeatKind, deck: Option<Deck>) -> LobbySeat {
    LobbySeat {
        kind,
        deck,
        account_id: (kind == SeatKind::Human).then(|| format!("account-{seat}")),
        ..LobbySeat::open(seat)
    }
}

fn status<T>(answer: Result<T, (StatusCode, Json<ErrorBody>)>) -> Option<StatusCode> {
    answer.err().map(|(status, _)| status)
}

#[test]
fn a_commander_among_the_rows_is_moved_out_of_the_library_with_its_printing() {
    let id = "b2c6aa39-2d2a-459c-a555-fb48ba993373";
    let row = format!("1 Island scryfall={id}");
    let loaded = loaded_deck(&deck(&["3 Forest", &row, "1 Island"], &["Island"]))
        .ok()
        .expect("a deck");
    assert_eq!(loaded.main.len(), 4, "three Forests and the other Island");
    assert_eq!(loaded.commanders.len(), 1);
    assert_eq!(loaded.commanders[0].index, index("Island"));
    let printed = baylee_core::deckrow::parse(&row).unwrap().print;
    assert_eq!(
        loaded.commanders[0],
        baylee_cards::decks::DeckCard::chosen(index("Island"), &printed)
    );
    assert!(loaded.main.iter().all(|card| *card != loaded.commanders[0]));
}

#[test]
fn a_commander_in_no_row_is_added_and_two_of_them_leave_one_row_each() {
    let outside = loaded_deck(&deck(&["3 Forest"], &["Island"])).ok().unwrap();
    assert_eq!((outside.main.len(), outside.commanders.len()), (3, 1));
    let two = loaded_deck(&deck(&["1 Island", "1 Forest"], &["Forest", "Island"]))
        .ok()
        .unwrap();
    assert!(two.main.is_empty());
    let leaders: Vec<_> = two.commanders.iter().map(|card| card.index).collect();
    assert_eq!(leaders, [index("Forest"), index("Island")]);
}

/// A card with a definition that claims less than is printed.
fn partial() -> &'static str {
    baylee_cards::all()
        .find(|def| matches!(def.coverage, baylee_cards::dsl::Coverage::Partial(_)))
        .expect("a card that is only partly read")
        .name()
}

/// One funnel: whatever list a card no game takes lies in, the deck reads and
/// is not played, and the refusal names every such card once.
#[test]
fn a_deck_with_a_card_nobody_can_play_reads_and_is_not_dealt() {
    let partial = partial();
    let holding = |card: &str| deck(&["59 Forest", &format!("1 {card}")], &[]);
    let mut decks = vec![holding("Chaos Orb"), holding(partial)];
    let mut side = deck(&["60 Forest"], &[]);
    side.sideboard = vec!["2 Chaos Orb".into()];
    decks.push(side);
    decks.push(deck(&["60 Forest"], &["Chaos Orb"]));
    for deck in &decks {
        assert!(read_deck(deck).is_ok(), "{:?}", deck.cards);
        let (status, Json(body)) = loaded_deck(deck).expect_err("refused");
        assert_eq!(status, StatusCode::CONFLICT);
        assert_eq!(body.unplayable.len(), 1, "{:?}", deck.cards);
        assert!(body.error.contains(&body.unplayable[0].name));
    }
    let both = deck(
        &["4 Chaos Orb", &format!("2 {partial}"), "1 Chaos Orb"],
        &[],
    );
    let (_, Json(body)) = loaded_deck(&both).expect_err("refused");
    let named: Vec<&str> = body.unplayable.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(named, ["Chaos Orb", partial], "each once");
}

/// A chair whose deck was sat down by something that did not ask, such as a
/// room kept over a restart into a build with fewer cards, still starts no
/// game.
#[test]
fn a_room_does_not_start_with_a_deck_that_holds_such_a_card() {
    let blocks = Blocks::default();
    let seats = [
        chair(0, SeatKind::Human, Some(deck(&["60 Forest"], &[]))),
        chair(
            1,
            SeatKind::Human,
            Some(deck(&["59 Forest", "1 Chaos Orb"], &[])),
        ),
    ];
    assert_eq!(
        status(room_preset(&blocks, &seats, 7)),
        Some(StatusCode::CONFLICT)
    );
}

#[test]
fn a_stored_deck_that_no_longer_reads_is_refused_and_not_dealt_short() {
    for bad in ["251 Forest", "1 No Such Card", "Forest", "0 Forest"] {
        assert_eq!(
            status(loaded_deck(&deck(&["1 Forest", bad], &[]))),
            Some(StatusCode::BAD_REQUEST),
            "{bad}"
        );
    }
    let mut side = deck(&["1 Forest"], &[]);
    side.sideboard = vec!["1 No Such Card".into()];
    assert_eq!(status(loaded_deck(&side)), Some(StatusCode::BAD_REQUEST));
}

#[test]
fn a_room_seats_its_people_and_its_house_as_the_lobby_has_them() {
    let blocks = Blocks::default();
    let mut house = chair(1, SeatKind::Ai, None);
    house.team = Some(2);
    let mut person = chair(0, SeatKind::Human, Some(deck(&["60 Forest"], &[])));
    person.team = Some(1);
    let preset = room_preset(&blocks, &[person, house], 7)
        .ok()
        .expect("a game");
    assert_eq!(preset.seed, 7);
    assert!(matches!(preset.seats[0].controller, SeatController::Open));
    assert!(matches!(preset.seats[1].controller, SeatController::Ai(_)));
    assert_eq!(
        (preset.seats[0].team, preset.seats[1].team),
        (Some(1), Some(2))
    );
    assert!(
        preset.seats[0]
            .deck
            .iter()
            .all(|entry| entry.card == index("Forest"))
    );
    assert!(!preset.seats[1].deck.is_empty(), "the house brings its own");
    // Nothing in what the engine is told names an account.
    let told = serde_json::to_string(&preset).unwrap();
    assert!(!told.contains("account-0"));
}

#[test]
fn a_room_with_one_side_is_no_game() {
    let seats = [0, 1].map(|seat| {
        let mut chair = chair(seat, SeatKind::Human, Some(deck(&["60 Forest"], &[])));
        chair.team = Some(1);
        chair
    });
    assert_eq!(
        status(room_preset(&Blocks::default(), &seats, 1)),
        Some(StatusCode::CONFLICT)
    );
}

#[test]
fn the_game_type_reaches_the_table_plan_and_the_rematch() {
    use baylee_core::preset::SpecialGameType;
    let mut game = lobby::LobbyGame::blank("table".into(), 1);
    game.seats = (0..5).map(|at| chair(at, SeatKind::Ai, None)).collect();
    for kind in [
        SpecialGameType::Star,
        SpecialGameType::Traitor(baylee_core::preset::TraitorSettings::default()),
        SpecialGameType::HiddenTeams(baylee_core::preset::HiddenTeamsSettings {
            sizes: vec![2, 3],
            top_cards: 7,
        }),
        SpecialGameType::Archenemy(baylee_core::preset::ArchenemySettings {
            boss: 2,
            boss_life: Some(71),
            ally_life: Some(29),
        }),
    ] {
        if matches!(kind, SpecialGameType::Archenemy(_)) {
            game.seats.truncate(4);
        }
        game.setup.game_type = Some(kind);
        let preset = table_preset(&Blocks::default(), &game, 4)
            .map_err(|(status, _)| status)
            .unwrap();
        assert_eq!(preset.house_rules.game_type, game.setup.game_type);
        let again = lobby::LobbyGame::rematch_of(&game, "again".into(), 2);
        assert_eq!(again.setup.game_type, game.setup.game_type);
    }
}

#[test]
fn giant_room_uses_the_selected_variant_even_with_house_decks() {
    let mut game = lobby::LobbyGame::blank("table".into(), 1);
    game.seats = [2, 1, 2, 1]
        .into_iter()
        .enumerate()
        .map(|(at, team)| {
            let mut seat = chair(at, SeatKind::Ai, None);
            seat.team = Some(team);
            seat
        })
        .collect();
    game.setup.two_headed_giant = true;
    for life in [30, 60] {
        game.setup.starting_life = life;
        assert!(game.all_ready());
        let preset = table_preset(&Blocks::default(), &game, 4).ok().unwrap();
        assert!(preset.house_rules.two_headed_giant);
        assert_eq!(preset.default_starting_life(), life);
        assert!(preset.seats.iter().all(|seat| seat.starting_life.is_none()));
        assert_eq!(preset.seats[0].team, Some(2));
        assert_eq!(preset.seats[2].team, Some(2));
    }
    game.seats[0].team = Some(1);
    assert!(!game.all_ready());
    assert_eq!(
        status(table_preset(&Blocks::default(), &game, 4)),
        Some(StatusCode::CONFLICT)
    );
    game.setup.two_headed_giant = false;
    assert!(game.all_ready(), "ordinary teams can be uneven");
}

#[test]
fn a_card_blocked_after_the_deck_was_chosen_keeps_the_game_from_starting() {
    let now = time::OffsetDateTime::now_utc();
    let blocks = Blocks::default();
    let seats = |cards: &[&str], commanders: &[&str]| {
        [
            chair(0, SeatKind::Human, Some(deck(&["60 Island"], &[]))),
            chair(1, SeatKind::Human, Some(deck(cards, commanders))),
        ]
    };
    let block = |until| Block {
        index: index("Forest").get(),
        name: "Forest".into(),
        reason: "a fault".into(),
        until,
    };
    let refused = |blocks: &Blocks, cards: &[&str], commanders: &[&str]| {
        room_preset(blocks, &seats(cards, commanders), 1).is_err()
    };
    assert!(!refused(&blocks, &["60 Forest"], &[]));
    blocks.set(vec![block(None)]);
    assert!(refused(&blocks, &["59 Island", "1 Forest"], &[]));
    assert!(
        refused(&blocks, &["60 Island"], &["Forest"]),
        "a commander too"
    );
    assert!(!refused(&blocks, &["60 Island"], &[]));
    blocks.set(vec![block(Some(now - time::Duration::seconds(1)))]);
    assert!(!refused(&blocks, &["60 Forest"], &[]), "its end has passed");
    blocks.set(vec![block(Some(now + time::Duration::hours(1)))]);
    assert!(refused(&blocks, &["60 Forest"], &[]));
}

#[test]
fn every_printing_at_a_table_is_named_once() {
    let mut preset = room_preset(
        &Blocks::default(),
        &[
            chair(0, SeatKind::Human, Some(deck(&["60 Forest"], &[]))),
            chair(
                1,
                SeatKind::Human,
                Some(deck(&["60 Forest", "1 Island"], &[])),
            ),
        ],
        1,
    )
    .ok()
    .unwrap();
    let prints = preset.prints.clone();
    preset.prints.extend(prints.clone());
    let named = table_prints(&preset);
    let mut once: Vec<String> = prints.iter().map(|p| p.scryfall_id.to_string()).collect();
    once.sort();
    once.dedup();
    assert_eq!(named, once);
    assert!(named.len() >= 2);
}

#[test]
fn a_dealt_chair_is_built_like_one_that_has_only_that_deck() {
    let blocks = Blocks::default();
    let mut forest = deck(&["60 Forest"], &[]);
    forest.id = "forest".into();
    let mut island = deck(&["60 Island"], &[]);
    island.id = "island".into();
    let mut game = lobby::LobbyGame::blank("table".into(), 1);
    game.seats = vec![
        chair(0, SeatKind::Human, Some(deck(&["60 Swamp"], &[]))),
        chair(1, SeatKind::Ai, None),
    ];
    game.seats[1].give_set(vec![forest, island.clone()]);
    let draw = game.draw_decks(|_| 1);
    let drawn = game
        .dealt(&draw, |game| table_preset(&blocks, game, 9))
        .ok()
        .unwrap();
    game.seats[1].give_deck(island.name.clone(), island);
    let single = table_preset(&blocks, &game, 9).ok().unwrap();
    assert_eq!(drawn, single, "the draw is in no field of the preset");
}

#[test]
fn a_blocked_card_in_any_deck_of_a_set_keeps_the_table_from_starting() {
    let blocks = Blocks::default();
    let mut game = lobby::LobbyGame::blank("table".into(), 1);
    game.seats = vec![chair(0, SeatKind::Ai, None)];
    game.seats[0].give_set(vec![
        deck(&["60 Island"], &[]),
        deck(&["59 Island", "1 Forest"], &[]),
    ]);
    let held = |blocks: &Blocks, game: &lobby::LobbyGame| {
        let decks = lobby::lineup::Lineup::of(game).read().ok().unwrap();
        hold_the_sets(blocks, &decks)
    };
    assert!(held(&blocks, &game).is_ok());
    blocks.set(vec![Block {
        index: index("Forest").get(),
        name: "Forest".into(),
        reason: "a fault".into(),
        until: None,
    }]);
    assert!(held(&blocks, &game).is_err());
}

std::thread_local! {
    /// How many decks this thread parsed ([`loaded_deck`]).
    pub(super) static READ: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// A waiting room: the host in chair 0, and in chair 1 the house without a
/// deck of the host's.
fn waiting() -> lobby::LobbyGame {
    let mut game = lobby::LobbyGame::blank("table".into(), 1);
    game.host = Some("account-0".into());
    game.seats = vec![
        chair(0, SeatKind::Human, Some(deck(&["60 Swamp"], &[]))),
        chair(1, SeatKind::Ai, None),
    ];
    game.seats[0].seat_token_hash = Some("token".into());
    game.review_decks(None, None);
    game
}

fn named(id: &str, cards: &str) -> Deck {
    let mut deck = deck(&[cards], &[]);
    deck.id = id.into();
    deck
}

/// The host may choose decks for a chair while a start is being checked: the
/// game that would start then is not the one the listing shows.
#[test]
fn decks_chosen_while_a_start_is_checked_keep_it_from_starting() {
    let blocks = Blocks::default();
    let set = || vec![named("a", "60 Forest"), named("b", "60 Island")];
    let mut game = waiting();
    let plan = Plan::of(&blocks, &mut game, 9).ok().unwrap();
    let stands = |plan: &Plan, game: &mut lobby::LobbyGame| {
        game.review_decks(None, None);
        plan.stands(&blocks, game).ok().unwrap()
    };
    assert!(stands(&plan, &mut game), "nothing changed");
    game.seats[1].give_set(set());
    assert!(game.all_ready());
    assert!(
        !stands(&plan, &mut game),
        "a chair that was dealt no deck has a set now"
    );

    // Whatever was drawn, also where the new set has that deck as well.
    let plan = Plan::of(&blocks, &mut game, 9).ok().unwrap();
    assert!(stands(&plan, &mut game));
    let mut more = set();
    more.push(named("c", "60 Plains"));
    game.seats[1].give_set(more);
    assert!(!stands(&plan, &mut game), "a deck more");
    game.seats[1].give_set(set());
    assert!(!stands(&plan, &mut game), "the same decks, saved anew");
    game.seats[1].give_set(Vec::<Deck>::new());
    assert!(!stands(&plan, &mut game), "no deck");
}

/// Every room of the gateway waits while the lock is held, so what a start
/// does under it parses nothing: the decks were read when they were chosen.
#[test]
fn a_start_parses_no_deck_that_was_read_when_it_was_chosen() {
    let blocks = Blocks::default();
    let mut game = waiting();
    let set = (0..12).map(|n| named(&n.to_string(), "60 Forest"));
    game.seats[1].give_set(set.collect::<Vec<_>>());
    let parsed = |game: &mut lobby::LobbyGame| {
        READ.set(0);
        let plan = Plan::of(&blocks, game, 9).ok().unwrap();
        assert!(plan.stands(&blocks, game).ok().unwrap());
        assert!(plan.lineup.read().is_ok());
        READ.get()
    };
    assert!(parsed(&mut game) > 12, "nobody has read them");
    game.review_decks(None, None);
    assert_eq!(parsed(&mut game), 0);
}

/// No engine was ordered: the room waits again, unless an administrator closed
/// the table in the same moment.
#[test]
fn a_table_closed_while_it_started_does_not_come_back() {
    let mut lobby = lobby::Lobby::default();
    let mut started = |state| {
        let mut game = waiting();
        game.state = state;
        game.started_at = Some(1);
        lobby.games.insert("table".into(), game);
        let back = back_to_waiting(&mut lobby, "table");
        (back, lobby.games["table"].state)
    };
    assert_eq!(started(LobbyState::Playing), (true, LobbyState::Waiting));
    assert_eq!(started(LobbyState::Over), (false, LobbyState::Over));
    assert!(!back_to_waiting(&mut lobby, "gone"));
}
