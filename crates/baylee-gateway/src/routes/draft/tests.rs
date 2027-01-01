use super::{
    Draft, DraftSource, Failure, Host, MAX_PODS, Player, Pod, check_free, check_space,
    matches::{AWAY, Opponent, Round},
};
use crate::{
    Lobby, LobbyState,
    blocks::{Block, Blocks},
    closing::{ClosedTable, Closings},
    social::{Social, invites::Invite},
};
use baylee_cards::draft::{DraftAction, DraftPhase};
use baylee_core::preset::{HouseRules, SeatController};
use baylee_protocol::v1::{Envelope, SeatDetached, envelope::Msg};
use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};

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
    completed(pod(n))
}

/// `pod` once every deck is built.
fn completed(mut pod: Pod) -> Pod {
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
fn who_drafts_together_is_known_by_the_pod() {
    let host = Host::default();
    host.pods.lock().push(pod(4));
    assert!(host.together("private-Ada", "private-Bo"));
    assert!(!host.together("private-Ada", "private-Cy"));
    assert!(!host.together("private-Cy", "private-Dee"));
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
fn sealed_builds_in_private_and_a_lone_human_does_not_wait_on_a_bye() {
    let set = baylee_draft::draft_sets(|_| true)
        .sets
        .into_iter()
        .find(baylee_cards::draft::DraftSet::full_size)
        .unwrap();
    let source = DraftSource::Sealed { set: set.code };
    let draft = Draft::new(&source, vec![false; 3], 12).unwrap();
    let mut pod = Pod::new(
        player("Ada"),
        "Sealed".into(),
        draft.product(&source),
        3,
        draft,
        0,
    );
    let lobby = Lobby::default();
    assert!(pod.table(0, &lobby, 0).view.is_none());
    ok(pod.start(0, 0));
    let table = pod.table(0, &lobby, 0);
    assert_eq!(table.seconds_left, Some(600));
    let view = table.view.unwrap();
    assert_eq!(view.phase, DraftPhase::Building);
    assert!(view.pack.is_empty());
    assert_eq!(view.ready, [false, true, true]);
    assert_eq!(view.pool.len(), 6 * usize::from(set.size));
    pod.tick(600);
    assert_eq!(pod.draft.phase(), DraftPhase::Complete);
    for n in 1..=2 {
        assert_eq!(pod.table(0, &lobby, 600).opponent, Some(n));
        pod.launched(0, format!("match-{n}"), 601);
        pod.advance(&lobby, 602);
    }
    assert!(pod.table(0, &lobby, 603).done);
    assert_eq!(pod.standings().rows.len(), 3);
}

#[test]
fn round_robin_pairs_each_chair_with_every_other_chair_exactly_once() {
    for seats in 2..=8 {
        for seat in 0..seats {
            let mut seen = vec![false; seats];
            seen[seat] = true;
            let mut byes = 0;
            for number in 1..=Round::count(seats) {
                let round = Round::new(number, seats);
                let other = round.opponent(seat);
                assert_eq!(round.opponent(other), seat);
                if other == seats {
                    byes += 1;
                    continue;
                }
                assert!(!seen[other]);
                seen[other] = true;
            }
            assert!(seen.into_iter().all(|v| v));
            assert_eq!(byes, seats % 2);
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
    assert!(!crate::social::follow::open(&game));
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

/// The players of one pairing meet the others next with the same decks, so to an
/// administrator in the draft each of its pairings is a table they sit at.
#[test]
fn nobody_follows_another_pairing_of_their_own_draft() {
    use crate::routes::watch::unseen::{Barred, barred};
    let mut pod = pod(4);
    for name in ["Cy", "Di"] {
        pod.join(player(name));
    }
    let mut pod = completed(pod);
    let pairing = |pod: &Pod| {
        let (blocks, rules) = (Blocks::default(), HouseRules::new_table());
        let mut game = ok(pod.game(&blocks, 0, Opponent::Human, rules, 12));
        game.engine = Some(unbounded_channel().0);
        game.engine_link = baylee_protocol::ENGINE_LINK;
        game
    };
    let game = pairing(&pod);
    let without = ["private-Cy", "private-Di"];
    for name in without {
        assert_eq!(game.resumable_seat(name), None, "{name} plays elsewhere");
        assert_eq!(barred(&game, name), Some(Barred::Seated), "{name}");
    }
    assert_eq!(barred(&game, "private-Eve"), None, "a stranger to it");
    // Who left it comes back to no draft, and meets nobody of it.
    let cy = pod.seat("private-Cy").expect("a chair");
    pod.leave(cy, 13);
    assert_eq!(barred(&pairing(&pod), "private-Cy"), None);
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
    fn places(pod: &Pod) -> Vec<(usize, u8)> {
        let rows = pod.standings().rows;
        rows.iter().map(|row| (row.seat, row.place)).collect()
    }
    // The lobby knows none of these games, so each counts as over.
    let lobby = Lobby::default();
    let mut pod = complete(4);
    assert_eq!(results(&pod, 0), [Open; 3]);
    assert!(places(&pod).iter().all(|&(_, place)| place == 1));
    // Round 1: Bo opens the game against Ada, so Bo is its seat 0.
    assert_eq!(pod.round.opponent(1), 0);
    play(&mut pod, 1, "a", Some(&[0]));
    pod.advance(&lobby, 11);
    assert_eq!(results(&pod, 1), [Won, Open, Open]);
    assert_eq!(results(&pod, 0), [Lost, Open, Open]);
    assert_eq!(results(&pod, 2), [Skipped, Open, Open]);
    // Two house chairs that never played have not lost either, and still
    // stand below Ada, who has.
    assert_eq!(places(&pod), [(1, 1), (0, 2), (2, 3), (3, 3)]);
    // Round 2: one game dies without a word, the other is a draw.
    assert_eq!(pod.round.number, 2);
    play(&mut pod, 0, "b", None);
    play(&mut pod, 1, "c", Some(&[]));
    pod.advance(&lobby, 21);
    assert_eq!(results(&pod, 0), [Lost, Drawn, Open]);
    assert_eq!(results(&pod, 1), [Won, Drawn, Open]);
    let rows = pod.standings().rows;
    assert_eq!((rows[0].seat, rows[0].wins, rows[0].draws), (1, 1, 1));
    // One draw each for the house players, who share their place, and Ada
    // lost a match beside hers.
    assert_eq!(places(&pod), [(1, 1), (2, 2), (3, 2), (0, 4)]);
    assert!(rows.iter().flat_map(|row| &row.matches).all(|m| !m.away));
    for row in &rows {
        for (round, m) in row.matches.iter().enumerate() {
            let other = rows.iter().find(|r| r.seat == m.opponent).unwrap();
            assert_eq!(other.matches[round].opponent, row.seat);
        }
    }
}

/// The chairs an engine was told have left for good.
fn left(told: &mut UnboundedReceiver<Envelope>) -> Vec<u32> {
    std::iter::from_fn(|| told.try_recv().ok())
        .map(|frame| match frame.msg {
            Some(Msg::SeatDetached(SeatDetached { seat, left: true })) => seat,
            other => panic!("{other:?}"),
        })
        .collect()
}

/// A match of chair 0's in the first round, begun at 100, and its engine's
/// end of the link.
fn begun(pod: &mut Pod, opponent: Opponent) -> (Lobby, String, UnboundedReceiver<Envelope>) {
    let rules = HouseRules::new_table();
    let mut game = ok(pod.game(&Blocks::default(), 0, opponent, rules, 100));
    let (link, told) = unbounded_channel();
    game.engine = Some(link);
    let id = game.id.clone();
    let mut lobby = Lobby::default();
    lobby.games.insert(id.clone(), game);
    pod.launched(0, id.clone(), 100);
    (lobby, id, told)
}

/// The result is what tells a player that they may go on, so the moment it can
/// be read the next round has to be there.
#[test]
fn whoever_reads_the_result_of_a_match_can_play_the_next_round() {
    let mut pod = complete(4);
    pod.leave(1, 0);
    let (lobby, id, _told) = begun(&mut pod, Opponent::House);
    let lobby = parking_lot::Mutex::new(lobby);
    let drafts = Host::default();
    drafts.pods.lock().push(pod);
    drafts.ended(&lobby, "another game", &[0]);
    assert_eq!(lobby.lock().games[&id].state, LobbyState::Playing);
    drafts.ended(&lobby, &id, &[1]);
    let mut pods = drafts.pods.lock();
    pods[0].advance(&lobby.lock(), 101);
    assert_eq!(ok(pods[0].confirm(0, 2, 101)), Some(Opponent::House));
}

/// The engine holds a game with nobody at it for a day.
#[test]
fn a_match_against_the_house_is_lost_after_ten_minutes_away_and_the_round_goes_on() {
    let mut pod = complete(4);
    pod.leave(1, 0);
    let (mut lobby, id, mut told) = begun(&mut pod, Opponent::House);
    pod.advance(&lobby, 100 + AWAY - 1);
    assert!(left(&mut told).is_empty(), "never came, but may yet");
    let chair = |lobby: &mut Lobby, owner, lost| {
        let chair = &mut lobby.games.get_mut(&id).unwrap().seats[0];
        (chair.socket_owner, chair.socket_lost) = (owner, lost);
    };
    chair(&mut lobby, Some(uuid::Uuid::now_v7()), None);
    pod.advance(&lobby, 9_000);
    chair(&mut lobby, None, Some(9_000));
    pod.advance(&lobby, 9_000 + AWAY - 1);
    assert!(
        left(&mut told).is_empty(),
        "a long game and a short absence"
    );
    pod.advance(&lobby, 9_000 + AWAY);
    assert_eq!(left(&mut told), [0]);
    pod.advance(&lobby, 9_001 + AWAY);
    assert!(left(&mut told).is_empty(), "told once");
    assert_eq!(pod.round.number, 1, "until the engine has closed the game");
    // What the engine then says does not count again.
    assert!(pod.ended(&id, &[0]));
    lobby.games.get_mut(&id).unwrap().state = LobbyState::Over;
    pod.advance(&lobby, 9_002 + AWAY);
    assert_eq!(pod.round.number, 2);
    let rows = pod.standings().rows;
    let shown: Vec<_> = rows
        .iter()
        .map(|row| {
            (
                row.seat,
                row.place,
                row.wins,
                row.losses,
                row.matches[0].away,
            )
        })
        .collect();
    assert_eq!(
        shown,
        [
            (1, 1, 1, 0, false),
            (0, 2, 0, 1, true),
            (2, 3, 0, 0, false),
            (3, 3, 0, 0, false)
        ]
    );
}

#[test]
fn a_player_at_the_table_plays_on_and_two_who_are_gone_both_lose() {
    let mut pod = complete(2);
    let (mut lobby, id, mut told) = begun(&mut pod, Opponent::Human);
    let seats = |lobby: &mut Lobby, owner, lost: [Option<u64>; 2]| {
        let seats = &mut lobby.games.get_mut(&id).unwrap().seats;
        seats[1].socket_owner = owner;
        for (seat, lost) in seats.iter_mut().zip(lost) {
            seat.socket_lost = lost;
        }
    };
    seats(&mut lobby, Some(uuid::Uuid::now_v7()), [Some(200), None]);
    pod.advance(&lobby, 40_000);
    assert!(left(&mut told).is_empty(), "the house sits in for Ada");
    seats(&mut lobby, None, [Some(200), Some(40_000)]);
    pod.advance(&lobby, 40_000 + AWAY - 1);
    assert!(left(&mut told).is_empty(), "Bo may come back");
    pod.advance(&lobby, 40_000 + AWAY);
    assert_eq!(left(&mut told), [0, 1]);
    for row in pod.standings().rows {
        assert_eq!((row.place, row.losses), (1, 1));
        assert!(row.matches[0].away);
    }
}

#[test]
fn a_draft_that_ends_by_its_age_takes_its_invites_along() {
    let (host, social) = (Host::default(), Social::new(true, 14));
    let (waiting, mut playing) = (pod(4), pod(2));
    ok(playing.start(0, 0));
    let ids = [waiting.id.clone(), playing.id.clone()];
    host.pods.lock().extend([waiting, playing]);
    for id in &ids {
        social.invites.lock().add(Invite {
            id: id.clone(),
            from: "private-Ada".into(),
            from_person: baylee_protocol::social::Person {
                tag: "#aa07".into(),
                handle: "Ada#aa07".into(),
                guest: false,
            },
            to: "private-Cy".into(),
            game: id.clone(),
            kind: baylee_protocol::social::InviteKind::Join,
            draft: None,
            table: baylee_protocol::social::TableBrief {
                name: "Draft".into(),
                seats: 4,
                taken: 2,
                state: "waiting".into(),
                locked: false,
            },
            issued: std::time::Instant::now(),
        });
    }
    let open = |id: &str| {
        let now = std::time::Instant::now();
        social.invites.lock().news(id, now).is_some()
    };
    host.expire(&social, 2 * 3600 - 1);
    assert!(open(&ids[0]) && open(&ids[1]));
    host.expire(&social, 2 * 3600);
    assert!(
        !open(&ids[0]) && open(&ids[1]),
        "only the waiting one is old"
    );
    host.expire(&social, 12 * 3600);
    assert!(!open(&ids[1]) && host.pods.lock().is_empty());
}

#[test]
fn guests_open_no_more_than_half_of_the_drafts() {
    let table = |guest| {
        let mut table = pod(2);
        table.guest = guest;
        table
    };
    let mut pods: Vec<Pod> = (0..MAX_PODS / 2).map(|_| table(true)).collect();
    assert!(check_space(&pods, "new", true).is_err());
    assert!(check_space(&pods, "new", false).is_ok());
    pods.pop();
    assert!(check_space(&pods, "new", true).is_ok());
    pods.extend((pods.len()..MAX_PODS).map(|_| table(false)));
    assert!(check_space(&pods, "new", true).is_err());
    assert!(check_space(&pods, "new", false).is_err());
}

/// An administrator takes a draft away: whoever sits in it reads why, nobody
/// else does, and the matches it had begun are named to be ended with it.
#[test]
fn a_closed_draft_tells_its_players_and_names_its_matches() {
    let host = Host::default();
    let mut playing = complete(4);
    playing.launched(0, "match".into(), 1);
    let (id, name) = (playing.id.clone(), playing.shown().name);
    let players: Vec<_> = playing.shown().players.into_iter().flatten().collect();
    let other = pod(2);
    let left = other.id.clone();
    host.pods.lock().extend([playing, other]);

    let closings = Closings::default();
    assert_eq!(host.seats(&id, &players[0]), Some(true));
    assert_eq!(host.seats(&id, "stranger"), Some(false));
    assert_eq!(host.close("no-such-draft", "x", &closings), None);
    let games = host.close(&id, "a rule dispute", &closings);
    assert_eq!(games, Some(vec!["match".to_owned()]), "each match once");
    assert_eq!(host.seats(&id, &players[0]), None, "it is gone");
    let told = ClosedTable {
        id,
        name,
        reason: "a rule dispute".into(),
    };
    for player in &players {
        assert_eq!(closings.of(player), std::slice::from_ref(&told));
    }
    assert!(closings.of("stranger").is_empty());
    assert_eq!(host.pods.lock()[0].id, left, "the other goes on");
}
