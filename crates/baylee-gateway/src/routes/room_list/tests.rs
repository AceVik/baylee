//! What a table's rules do to its decks, without a store.

use super::*;
use crate::lobby;

/// A list of `format` that names no card, the host's own.
fn list(format: &str) -> RoomList {
    let mut body = ListBody::default();
    body.row.format = format.into();
    RoomList::of(Uuid::now_v7(), body)
}

/// What a door reads of a table with these rules.
fn guard_of(game: &mut LobbyGame, rules: RoomRules) -> Guard {
    game.rules = rules;
    Guard {
        terms: game.terms(),
        facts: None,
    }
}

/// What a start asks of the table, with the lobby's lock left out.
fn hold_the_table(
    game: &mut LobbyGame,
    guard: Option<&Guard>,
) -> Result<(), (StatusCode, Json<ErrorBody>)> {
    same_rules(game, guard)?;
    let table = Lineup::of(game);
    let decks = table.read()?;
    guard.map_or(Ok(()), |guard| {
        super::hold_the_table(guard, &table, &decks, |failing| {
            assert!(table.stands(game));
            game.unready(failing);
        })
    })
}

#[test]
fn giant_overlap_blocks_a_listed_table_but_not_casual_play() {
    let mut game = LobbyGame::blank("table".into(), 1);
    game.setup.two_headed_giant = true;
    game.setup.starting_life = 30;
    game.seats = [1, 1, 2, 2]
        .into_iter()
        .enumerate()
        .map(|(at, team)| {
            let mut seat = lobby::LobbySeat::open(at);
            seat.team = Some(team);
            seat.said_ready = true;
            seat.deck = Some(Deck {
                id: format!("deck-{at}"),
                account_id: format!("player-{at}"),
                kind: "account".into(),
                name: "test".into(),
                format: FREEFORM.into(),
                description: None,
                origin: None,
                version: 1,
                cards: if at < 2 {
                    vec!["59 Forest".into(), "1 Llanowar Elves".into()]
                } else {
                    vec!["60 Forest".into()]
                },
                sideboard: vec![],
                commanders: vec![],
                sleeve: None,
                playmat: None,
                updated_at: 0,
                offered: true,
            });
            seat
        })
        .collect();
    assert!(hold_the_table(&mut game, None).is_ok());
    let guard = guard_of(&mut game, RoomRules::of_pair(None, Some(list(FREEFORM))));
    assert!(hold_the_table(&mut game, None).is_err());
    assert!(matches!(
        hold_the_table(&mut game, Some(&guard)),
        Err((StatusCode::CONFLICT, _))
    ));
    assert!(!game.seats[0].said_ready && !game.seats[1].said_ready);
    assert!(game.seats[2].said_ready && game.seats[3].said_ready);
    game.seats[1].team = Some(2);
    game.seats[2].team = Some(1);
    assert!(hold_the_table(&mut game, Some(&guard)).is_ok());

    // Of a set every deck is held to it, whichever would be drawn.
    let fine = game.seats[3].deck.clone().unwrap();
    let clash = game.seats[0].deck.clone().unwrap();
    game.seats[2].deck = None;
    game.seats[2].give_set(vec![fine.clone(), fine.clone()]);
    assert!(hold_the_table(&mut game, Some(&guard)).is_ok());
    game.seats[2].give_set(vec![fine, clash]);
    assert!(hold_the_table(&mut game, Some(&guard)).is_err());
}

#[test]
fn a_set_with_one_deck_the_list_refuses_keeps_the_table_from_starting() {
    let deck = |cards: &str| Deck {
        id: cards.into(),
        account_id: "host".into(),
        kind: "account".into(),
        name: cards.into(),
        format: FREEFORM.into(),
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
    };
    let mut game = LobbyGame::blank("table".into(), 1);
    let guard = guard_of(&mut game, RoomRules::of_pair(None, Some(list("modern"))));
    game.seats = vec![lobby::LobbySeat::open(0)];
    game.seats[0].kind = lobby::SeatKind::Ai;
    game.seats[0].give_set(vec![deck("60 Forest"), deck("60 Island")]);
    assert!(hold_the_table(&mut game, Some(&guard)).is_ok());
    game.seats[0].give_set(vec![deck("60 Forest"), deck("59 Island")]);
    assert!(hold_the_table(&mut game, Some(&guard)).is_err());
    assert!(!game.seats[0].off_list, "nothing has read the decks yet");
    game.review_decks(None, None);
    assert!(game.seats[0].off_list);
}

/// A new format or list is worked out for every deck of the table beside
/// the lobby, once: the change itself validates nothing under the lock,
/// and neither does the way back to a format asked before.
#[test]
fn a_change_of_the_rules_validates_no_deck_under_the_lock() {
    use crate::lobby::warnings::VALIDATED;
    let mut game = LobbyGame::blank("table".into(), 1);
    game.seats = vec![LobbySeat::open(0), LobbySeat::open(1)];
    for seat in &mut game.seats {
        seat.kind = lobby::SeatKind::Ai;
        seat.give_set(vec![plain("60 Forest"), plain("59 Island")]);
    }
    game.review_decks(None, None);
    let counted = |run: &mut dyn FnMut()| {
        VALIDATED.set(0);
        run();
        VALIDATED.get()
    };
    // A list its host wrote is asked beside the part everybody may read.
    let (modern, legacy) = (list("modern"), list("legacy"));
    for (list, new) in [(&modern, 8), (&legacy, 8), (&modern, 0), (&legacy, 0)] {
        let format = &list.body.row.format;
        let rules = RoomRules::of_pair(None, Some(list.clone()));
        let mut table = game.ahead();
        table.terms.rules = rules.clone();
        let beside = counted(&mut || table.judge(None));
        assert_eq!(beside, new, "{format}");
        let under = counted(&mut || {
            game.rules = rules.clone();
            game.review_decks(None, None);
        });
        assert_eq!(under, 0, "{format}");
        assert!(game.seats.iter().all(|seat| seat.off_list), "{format}");
    }
    // A setup that plays by other rules is asked for the same way.
    let mut setup = game.setup.clone();
    setup.two_headed_giant = true;
    setup.starting_life = 60;
    let mut table = game.ahead();
    table.terms.set_up(&setup);
    table.judge(None);
    let under = counted(&mut || {
        game.setup = setup.clone();
        game.review_decks(None, None);
    });
    assert_eq!(under, 0);
    // A deck that came in between is judged there and then.
    game.seats[0].give_set(vec![plain("60 Forest"), plain("60 Plains")]);
    assert_eq!(counted(&mut || game.review_decks(None, None)), 4);
}

/// The format of a table that goes by its host's deck changes with the
/// host. Two players who hand it to and fro with a new format each time
/// make nobody wait: the lock is held to look the answers up, and
/// whoever changes the table meanwhile works nothing out either.
#[test]
fn a_table_handed_on_validates_no_deck_under_the_lock() {
    use crate::lobby::warnings::VALIDATED;
    let counted = |run: &mut dyn FnMut()| {
        VALIDATED.set(0);
        run();
        VALIDATED.get()
    };
    let mut game = LobbyGame::blank("table".into(), 1);
    game.host = Some("ada".into());
    for (at, account) in ["ada", "ben"].into_iter().enumerate() {
        let mut seat = LobbySeat::open(at);
        seat.account_id = Some(account.into());
        seat.joined_seq = Some(at as u64);
        seat.deck = Some(plain("60 Forest"));
        game.seats.push(seat);
    }
    for at in 2..8 {
        let mut seat = LobbySeat::open(at);
        seat.kind = lobby::SeatKind::Ai;
        seat.give_set(vec![plain("60 Forest"), plain("59 Island")]);
        game.seats.push(seat);
    }
    let mut lobby = lobby::Lobby::default();
    lobby.games.insert("table".into(), game);
    let formats = ["modern", "legacy", "vintage", "pauper", "pioneer", "modern"];
    for (turn, format) in formats.into_iter().enumerate() {
        let next = (turn + 1) % 2;
        let mut open = Vec::new();
        let under = counted(&mut || {
            let game = lobby.games.get_mut("table").expect("the table");
            if let Some(deck) = &mut game.seats[next].deck {
                deck.format = format.into();
            }
            assert!(game.hand_over_host());
            game.review_decks(None, None);
            open = lobby.unjudged(None);
        });
        assert_eq!((under, open.len()), (0, 1), "{format}");
        let beside = counted(&mut || open[0].judge(None));
        assert!(beside >= 12, "{format}: {beside}");
        assert_eq!(counted(&mut || open = lobby.unjudged(None)), 0);
        assert!(open.is_empty(), "{format}");
        let game = lobby.games.get_mut("table").expect("the table");
        assert_eq!(game.judged, crate::lobby::warnings::Judged::Yes);
        let short = game.seats[2].clone();
        let warning = game.warning_for(&short, "ada");
        assert_eq!(warning.map(|one| one.format).as_deref(), Some(format));
    }
}

/// Where nothing ever comes to judge a table that was handed on, the
/// deck a player then chooses still has its warning, and only that one
/// is worked out.
#[test]
fn a_deck_chosen_at_an_unjudged_table_is_warned_of() {
    use crate::lobby::warnings::VALIDATED;
    let mut game = LobbyGame::blank("table".into(), 1);
    game.host = Some("ada".into());
    for (at, account) in ["ada", "ben", "eve"].into_iter().enumerate() {
        let mut seat = LobbySeat::open(at);
        seat.account_id = Some(account.into());
        seat.joined_seq = Some(at as u64);
        seat.seat_token_hash = Some("test".into());
        seat.deck = Some(plain("59 Island"));
        game.seats.push(seat);
    }
    if let Some(deck) = &mut game.seats[1].deck {
        deck.format = "modern".into();
    }
    assert!(game.hand_over_host());
    VALIDATED.set(0);
    game.review_decks(None, Some(2));
    assert_eq!(VALIDATED.get(), 1);
    let warned = |at: usize| {
        let seat = game.seats[at].clone();
        game.warning_for(&seat, "eve").map(|one| one.format)
    };
    assert_eq!(warned(2).as_deref(), Some("modern"));
    assert_eq!(warned(1), None);
    assert_eq!(game.judged, crate::lobby::warnings::Judged::No);
}

fn plain(cards: &str) -> Deck {
    Deck {
        id: cards.into(),
        account_id: "host".into(),
        kind: "account".into(),
        name: cards.into(),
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

/// A list that bans `card`, the host's own.
fn banning(card: &str) -> RoomList {
    let index = baylee_cards::decks::by_name(card).expect("a card of the pool");
    let def = baylee_cards::by_index(index).expect("a card of the pool");
    let mut body = ListBody::default();
    body.row.format = FREEFORM.into();
    body.row.name = "Ours".into();
    body.entries = vec![baylee_cardtext::ListEntry {
        oracle_id: def.oracle_id.into(),
        status: baylee_cardtext::ListStatus::Banned,
        index: Some(index.get()),
        name: card.into(),
    }];
    RoomList::of(Uuid::now_v7(), body)
}

fn admitted(formats: &[&str], bans: Bans, strict: bool) -> RoomRules {
    let formats = formats.iter().map(|format| Admitted {
        format: (*format).into(),
        ..Admitted::default()
    });
    RoomRules {
        formats: formats.collect(),
        bans,
        strict,
    }
}

/// A host and a guest, whose deck this is.
fn pair_with(deck: &Deck) -> LobbyGame {
    let mut game = LobbyGame::blank("table".into(), 1);
    game.host = Some("ada".into());
    for (at, account) in ["ada", "ben"].into_iter().enumerate() {
        let mut seat = LobbySeat::open(at);
        seat.account_id = Some(account.into());
        seat.seat_token_hash = Some("token".into());
        seat.said_ready = true;
        let mut deck = deck.clone();
        deck.account_id = account.into();
        seat.deck = Some(deck);
        game.seats.push(seat);
    }
    game.seats[0].deck = Some(plain("60 Forest"));
    game
}

#[test]
fn a_table_that_only_warns_turns_nothing_away_and_says_what_is_wrong() {
    let mut ringed = plain("59 Forest");
    ringed.cards.push("1 Sol Ring".into());
    let ring = baylee_cards::decks::by_name("Sol Ring").unwrap().get();
    let banned = Problem::ListBanned { card: ring };
    for strict in [false, true] {
        let mut game = pair_with(&ringed);
        let rules = admitted(
            &["modern", "legacy"],
            Bans::List(banning("Sol Ring")),
            strict,
        );
        let guard = guard_of(&mut game, rules);
        game.review_decks(None, None);
        assert_eq!(guard.admit(&ringed).is_err(), strict);
        assert_eq!(game.seats[1].off_list, strict, "it would be turned away");
        let held = hold_the_table(&mut game, Some(&guard));
        assert_eq!(held.is_err(), strict, "the start");
        assert_eq!(game.seats[1].said_ready, !strict);
        // The chair says it either way: its player which card, the others
        // that the table's list has one.
        let mine = game.warning_for(&game.seats[1], "ben").expect("a warning");
        assert_eq!(mine.problems, [banned]);
        let theirs = game.warning_for(&game.seats[1], "ada").expect("a warning");
        assert!(theirs.problems.is_empty());
        assert_eq!(theirs.hidden, [baylee_cardtext::HiddenViolation::RoomList]);
    }
}

#[test]
fn a_refusal_names_the_bans_the_deck_was_held_to() {
    let mut game = pair_with(&plain("60 Forest"));
    let mut rules = admitted(&["modern", "commander"], Bans::Format, true);
    rules.formats[0].bans = Some(Bans::List(banning("Sol Ring")));
    let guard = guard_of(&mut game, rules);
    let refused = |deck: &Deck| guard.admit(deck).err().and_then(|(_, body)| body.0.refused);
    let mut ringed = plain("59 Forest");
    ringed.cards.push("1 Sol Ring".into());
    let refusal = refused(&ringed).expect("a refusal");
    assert_eq!((&*refusal.list, &*refusal.format), ("Ours", "modern"));
    // The same card in the other format: its own bans hold there.
    ringed.format = "commander".into();
    let refusal = refused(&ringed).expect("a refusal");
    assert_eq!(
        (&*refusal.list, &*refusal.format),
        ("commander", "commander")
    );
    let listed = |problem: &Problem| matches!(problem, Problem::ListBanned { .. });
    assert!(!refusal.problems.iter().any(listed));
    assert!(refused(&plain("60 Forest")).is_none());
}

#[test]
fn a_strict_table_that_goes_by_its_host_holds_the_hosts_new_deck_to_itself() {
    let mut game = pair_with(&plain("60 Forest"));
    game.seats[0].deck.as_mut().unwrap().format = "modern".into();
    let mut guard = guard_of(&mut game, admitted(&[], Bans::Format, true));
    let mut leaderless = plain("99 Forest");
    leaderless.format = "commander".into();
    assert!(guard.admit(&leaderless).is_ok(), "a Modern table takes it");
    guard.host_plays("commander");
    assert!(
        guard.admit(&leaderless).is_err(),
        "a Commander table does not"
    );
}

#[test]
fn bans_can_be_lifted_and_the_format_stays() {
    // Without a catalog the compiled bans are asked, which Two-Headed Giant
    // alone has beside European Highlander.
    let mut short = plain("59 Forest");
    short.format = "modern".into();
    let mut game = pair_with(&short);
    let guard = guard_of(&mut game, admitted(&["modern"], Bans::None, true));
    let (_, body) = guard.admit(&short).expect_err("sixty cards all the same");
    let refusal = body.0.refused.expect("the reasons");
    assert_eq!(refusal.problems, [Problem::TooFew { have: 59, need: 60 }]);
}
