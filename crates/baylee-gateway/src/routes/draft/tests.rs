use super::{
    Draft, DraftSource, Failure, Host, Player, Pod, check_free,
    matches::{Opponent, Round},
};
use crate::{
    Lobby, LobbyState,
    blocks::{Block, Blocks},
};
use baylee_cards::draft::{DraftAction, DraftPhase};
use baylee_core::preset::{HouseRules, SeatController};

fn player(name: &str) -> Player {
    Player {
        account: format!("private-{name}"),
        handle: format!("{name}#aa07"),
    }
}

fn pod(n: usize) -> Pod {
    let source = DraftSource::Baylee { set: None };
    let draft = Draft::new(&source, vec![false; n], 53).expect("shuffled deal");
    let mut pod = Pod::new(
        player("Ada"),
        "Draft".to_owned(),
        baylee_draft::product(&source),
        n,
        draft,
        0,
    );
    pod.join(player("Bo"));
    pod
}

fn ok<T>(value: Result<T, Failure>) -> T {
    value.unwrap_or_else(|(_, body)| panic!("{}", body.error))
}

fn complete(n: usize) -> Pod {
    let mut pod = pod(n);
    ok(pod.start(0, 0));
    for _ in 0..64 {
        if pod.draft.phase() == DraftPhase::Complete {
            return pod;
        }
        pod.draft.timeout();
    }
    panic!("every draft has a bounded number of steps");
}

#[test]
fn waiting_roster_has_no_accounts_or_packs_and_only_the_host_can_deal() {
    let mut pod = pod(4);
    let public = serde_json::to_string(&pod.room()).unwrap();
    assert!(public.contains("Ada#aa07"));
    for private in ["private-", "pack", "pool", "seed"] {
        assert!(!public.contains(private));
    }
    let lobby = Lobby::default();
    assert!(pod.table(0, &lobby, 0).view.is_none());
    assert!(pod.start(1, 0).is_err());
    assert!(
        pod.act(
            0,
            DraftAction::Pick {
                round: 1,
                pick: 1,
                index: 0
            },
            0
        )
        .is_err()
    );
    assert!(check_free(std::slice::from_ref(&pod), "private-Ada").is_err());
    pod.leave(0, 0);
    assert_eq!(pod.seat("private-Bo"), Some(0));
    ok(pod.start(0, 0));
    assert!(!pod.open());
    assert_eq!(pod.room().players, ["Bo#aa07", "AI", "AI", "AI"]);
    assert_eq!(pod.draft.view(0).unwrap().ready, [false, true, true, true]);
}

#[test]
fn reconnect_reveals_only_your_pick_and_one_timeout_does_not_skip_the_next_pack() {
    let mut pod = pod(4);
    let lobby = Lobby::default();
    ok(pod.start(0, 1));
    let before = pod.table(1, &lobby, 1).view.unwrap();
    let picked = pod.draft.view(0).unwrap().pack[0];
    let choice = DraftAction::Pick {
        round: 1,
        pick: 1,
        index: 0,
    };
    ok(pod.act(0, choice.clone(), 30));
    let seat = pod.seat("private-Ada").unwrap();
    let recovered = pod.table(seat, &lobby, 40);
    assert_eq!(recovered.seconds_left, Some(21));
    let mine = recovered.view.unwrap();
    assert_eq!(mine.pool, [picked]);
    assert!(mine.pack.is_empty());
    let theirs = pod.table(1, &lobby, 40).view.unwrap();
    assert_eq!(theirs.pack, before.pack);
    assert!(theirs.pool.is_empty());
    pod.tick(61);
    pod.tick(61);
    assert_eq!(pod.draft.view(0).unwrap().pick, 2);
    assert_eq!(pod.draft.view(1).unwrap().pool.len(), 1);
    assert!(pod.act(0, choice, 61).is_err());
}

#[test]
fn account_deletion_fills_a_started_chair_and_the_last_departure_reclaims_the_pod() {
    let host = Host::default();
    let mut pod = pod(2);
    ok(pod.start(0, 0));
    host.pods.lock().push(pod);
    host.forget(&["private-Ada".to_owned()], 10);
    {
        let pods = host.pods.lock();
        assert_eq!(pods[0].room().players, ["AI", "Bo#aa07"]);
        assert_eq!(pods[0].seat("private-Bo"), Some(1));
        assert_eq!(pods[0].draft.view(1).unwrap().ready, [true, false]);
    }
    host.forget(&["private-Bo".to_owned()], 10);
    assert!(host.pods.lock().is_empty());
}

#[test]
fn round_robin_pairs_each_chair_with_every_other_chair_exactly_once() {
    for seats in [2, 4, 6, 8] {
        for seat in 0..seats {
            let mut seen = vec![false; seats];
            seen[seat] = true;
            for number in 1..seats {
                let round = Round::new(number, seats);
                let other = round.opponent(seat);
                assert_eq!(round.opponent(other), seat);
                assert!(!seen[other]);
                seen[other] = true;
            }
            assert!(seen.into_iter().all(|v| v));
        }
    }
}

#[test]
fn a_confirmed_duel_uses_only_registered_copies_and_can_be_reclaimed_once_per_account() {
    let mut pod = complete(2);
    let mut lobby = Lobby::default();
    assert_eq!(ok(pod.confirm(0, 1, 10)), None);
    assert!(pod.table(0, &lobby, 11).waiting);
    assert_eq!(ok(pod.confirm(1, 1, 12)), Some(Opponent::Human));
    let game = ok(pod.game(
        &Blocks::default(),
        1,
        Opponent::Human,
        HouseRules::new_table(),
        12,
    ));
    let preset = game.preset.as_ref().unwrap();
    assert!(!game.allow_spectators);
    assert_eq!(game.resumable_seat("private-Ada"), Some(1));
    assert_eq!(game.resumable_seat("private-Bo"), Some(0));
    assert_eq!(game.resumable_seat("spectator"), None);
    let decks = pod.draft.decks().unwrap();
    for (spec, deck) in preset.seats.iter().zip(decks.iter().rev()) {
        assert_eq!(spec.controller, SeatController::Open);
        assert!(
            spec.deck
                .iter()
                .map(|c| c.card)
                .eq(deck.main.iter().map(|c| c.index))
        );
        assert!(
            spec.sideboard
                .iter()
                .map(|c| c.card)
                .eq(deck.sideboard.iter().map(|c| c.index))
        );
    }
    let id = game.id.clone();
    lobby.games.insert(id.clone(), game);
    pod.launched(1, id.clone(), 12);
    assert!(pod.confirm(1, 1, 13).is_err());
    pod.advance(&lobby, 500);
    assert_eq!(pod.table(0, &lobby, 500).game_id.as_ref(), Some(&id));
    lobby.games.get_mut(&id).unwrap().state = LobbyState::Over;
    pod.advance(&lobby, 501);
    assert!(pod.table(0, &lobby, 501).done);
    assert!(pod.confirm(1, 1, 502).is_err());
}

/// The rematch room copies each player's saved deck, and a drafted deck is
/// none: both players would wait at a table with nothing to play.
#[test]
fn a_draft_match_leads_on_to_the_next_round_and_never_to_a_rematch() {
    let pod = complete(2);
    for opponent in [Opponent::Human, Opponent::House] {
        let mut game = ok(pod.game(&Blocks::default(), 0, opponent, HouseRules::new_table(), 12));
        game.state = LobbyState::Over;
        let (status, body) = crate::routes::rematch::may_rematch(&game, "private-Ada")
            .expect_err("no rematch of a draft match");
        assert_eq!(status, crate::StatusCode::CONFLICT);
        assert!(body.error.contains("draft"), "{}", body.error);
    }
}

#[test]
fn after_timeout_the_house_plays_without_claiming_the_absent_account() {
    let mut pod = complete(4);
    assert_eq!(ok(pod.confirm(0, 1, 0)), None);
    assert_eq!(ok(pod.confirm(0, 1, 119)), None);
    assert_eq!(ok(pod.confirm(0, 1, 120)), Some(Opponent::House));
    let blocks = Blocks::default();
    let game = ok(pod.game(&blocks, 0, Opponent::House, HouseRules::new_table(), 120));
    assert!(game.seats[1].account_id.is_none());
    assert!(matches!(
        game.preset.as_ref().unwrap().seats[1].controller,
        SeatController::Ai(_)
    ));
    blocks.set(vec![Block {
        index: pod.draft.decks().unwrap()[1].main[0].index.get(),
        name: "hidden".to_owned(),
        reason: "hidden".to_owned(),
        until: None,
    }]);
    let (_, body) = pod
        .game(&blocks, 0, Opponent::House, HouseRules::new_table(), 121)
        .err()
        .expect("blocked card");
    assert!(!body.error.contains("hidden"));
    pod.launched(0, game.id, 120);
    pod.advance(&Lobby::default(), 130);
    assert_eq!(pod.round.number, 2);
    assert!(pod.confirm(0, 1, 131).is_err());
    assert_eq!(ok(pod.confirm(0, 2, 131)), Some(Opponent::House));
}

#[test]
fn the_next_round_waits_for_every_launched_table_and_skips_unclaimed_pairs_only_after_grace() {
    let mut pod = pod(4);
    pod.join(player("Cy"));
    pod.join(player("Di"));
    ok(pod.start(0, 0));
    for _ in 0..64 {
        pod.draft.timeout();
    }
    let mut lobby = Lobby::default();
    let mut start = |pod: &mut Pod, seat: usize, now| {
        let game = ok(pod.game(
            &Blocks::default(),
            seat,
            Opponent::Human,
            HouseRules::new_table(),
            now,
        ));
        let id = game.id.clone();
        pod.launched(seat, id.clone(), now);
        lobby.games.insert(id.clone(), game);
        id
    };
    let a = start(&mut pod, 0, 10);
    let b = start(&mut pod, 2, 20);
    assert_eq!(pod.table(1, &lobby, 20).game_id, Some(a.clone()));
    assert_eq!(pod.table(3, &lobby, 20).game_id, Some(b.clone()));
    lobby.games.get_mut(&a).unwrap().state = LobbyState::Over;
    pod.advance(&lobby, 300);
    assert!(pod.table(1, &lobby, 300).waiting);
    assert_eq!(pod.round.number, 1);
    lobby.games.get_mut(&b).unwrap().state = LobbyState::Over;
    pod.advance(&lobby, 301);
    assert_eq!(pod.round.number, 2);
    // A reaped game counts as finished. Unclaimed seats still have time.
    pod.launched(0, "reaped".to_owned(), 310);
    pod.advance(&lobby, 549);
    assert_eq!(pod.round.number, 2);
    pod.advance(&lobby, 550);
    assert_eq!(pod.round.number, 3);
}

#[test]
fn standings_count_what_the_engine_named_and_close_what_was_never_played() {
    use baylee_cards::draft::MatchResult::{Drawn, Lost, Open, Running, Skipped, Won};
    fn results(pod: &Pod, seat: usize) -> Vec<baylee_cards::draft::MatchResult> {
        let rows = pod.standings().rows;
        let row = rows.iter().find(|row| row.seat == seat).unwrap();
        row.matches.iter().map(|m| m.result).collect()
    }
    fn play(pod: &mut Pod, seat: usize, game: &str, winners: Option<&[u32]>) {
        let round = pod.round.number;
        pod.launched(seat, game.to_owned(), 10);
        assert_eq!(results(pod, seat)[round - 1], Running);
        assert!(!pod.ended("another game", &[0]));
        if let Some(winners) = winners {
            assert!(pod.ended(game, winners));
        }
    }
    // The lobby knows none of these games, so each counts as over.
    let lobby = Lobby::default();
    let mut pod = complete(4);
    assert_eq!(results(&pod, 0), [Open; 3]);
    // Round 1: Bo opens the game against Ada, so Bo is its seat 0.
    assert_eq!(pod.round.opponent(1), 0);
    play(&mut pod, 1, "a", Some(&[0]));
    pod.advance(&lobby, 11);
    assert_eq!(results(&pod, 1), [Won, Open, Open]);
    assert_eq!(results(&pod, 0), [Lost, Open, Open]);
    assert_eq!(results(&pod, 2), [Skipped, Open, Open]);
    // Round 2: one game dies without a word, the other is a draw.
    assert_eq!(pod.round.number, 2);
    play(&mut pod, 0, "b", None);
    play(&mut pod, 1, "c", Some(&[]));
    pod.advance(&lobby, 21);
    assert_eq!(results(&pod, 0), [Lost, Drawn, Open]);
    assert_eq!(results(&pod, 1), [Won, Drawn, Open]);
    let rows = pod.standings().rows;
    assert_eq!((rows[0].seat, rows[0].wins, rows[0].draws), (1, 1, 1));
    let order: Vec<_> = rows.iter().map(|row| row.seat).collect();
    // Ada lost once, the two house players never did.
    assert_eq!(order, [1, 2, 3, 0]);
    for row in &rows {
        for (round, m) in row.matches.iter().enumerate() {
            let other = rows.iter().find(|r| r.seat == m.opponent).unwrap();
            assert_eq!(other.matches[round].opponent, row.seat);
        }
    }
}
