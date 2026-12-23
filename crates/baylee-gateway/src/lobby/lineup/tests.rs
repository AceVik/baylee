//! A lineup is the decks themselves and not their names.

use super::*;

fn deck(id: &str, cards: &str) -> Deck {
    Deck {
        id: id.into(),
        account_id: "host".into(),
        kind: "account".into(),
        name: id.into(),
        format: "freeform".into(),
        description: None,
        origin: None,
        version: 1,
        cards: vec![cards.into()],
        sideboard: vec![],
        commanders: vec![],
        sleeve: None,
        playmat: None,
        updated_at: 0,
        offered: true,
    }
}

fn table(decks: Vec<Deck>) -> LobbyGame {
    let mut game = LobbyGame::blank("table".into(), 1);
    game.seats = vec![LobbySeat::open(0), LobbySeat::open(1)];
    game.seats[1].kind = SeatKind::Ai;
    game.seats[1].give_set(decks);
    game
}

#[test]
fn every_deck_a_chair_may_play_is_in_it_and_the_houses_own() {
    let count = |game: &LobbyGame| {
        let decks = Lineup::of(game).read().ok().unwrap();
        decks.iter().map(Vec::len).collect::<Vec<_>>()
    };
    let mut game = table(vec![deck("a", "60 Forest"), deck("b", "60 Island")]);
    assert_eq!(count(&game), [0, 2]);
    game.review_decks(None, None);
    assert_eq!(count(&game), [0, 2]);
    assert_eq!(count(&table(Vec::new())), [0, 1], "the house's");
}

#[test]
fn a_deck_that_does_not_read_refuses_the_start_whatever_would_be_drawn() {
    let mut game = table(vec![deck("a", "60 Forest"), deck("b", "1 No Such Card")]);
    assert!(Lineup::of(&game).read().is_err());
    game.review_decks(None, None);
    assert!(Lineup::of(&game).read().is_err(), "nor is it passed over");
}

#[test]
fn another_partner_or_another_life_is_another_table() {
    let mut game = table(vec![deck("a", "60 Forest"), deck("b", "60 Island")]);
    game.setup.two_headed_giant = true;
    for seat in &mut game.seats {
        seat.team = Some(1);
        seat.give_set(vec![deck("a", "60 Forest"), deck("b", "60 Island")]);
    }
    game.review_decks(None, None);
    let before = Lineup::of(&game);
    assert!(before.stands(&game));
    assert_eq!(before.partner(0), Some(1));
    game.setup.starting_life = 60;
    assert!(!before.stands(&game));
    let before = Lineup::of(&game);
    game.seats[1].team = Some(2);
    assert!(!before.stands(&game));
}
