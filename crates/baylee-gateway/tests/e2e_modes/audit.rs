//! Records contain inputs and hashes, not a copy of anybody's hand. Rebuild
//! each decision from its prefix, including the house's private projection.
use super::{cases::Case, play::Played};
use baylee_core::{
    ids::PlayerId,
    preset::{GamePreset, GameType, LoopPolicy, star_enemies},
};
use baylee_engine::{
    choice::{Pending, PlayerAction},
    engine::{DetectLoops, LoopDetection, NoLoopDetection},
    state::GameState,
    win::{EndReason, GameResult},
    zone::ZoneLocation,
};
use baylee_gamehost::{
    Session,
    record::{self, Line, Source},
};
use baylee_view::PlayerView;
use sea_orm::{ConnectionTrait, DatabaseConnection, Statement};
use std::io::Read;

pub(super) struct Stored {
    pub bytes: Vec<u8>,
    pub winners: Vec<u8>,
    pub turn: u32,
    pub reason: String,
}

pub(super) async fn load(db: &DatabaseConnection, id: &str) -> Stored {
    loop {
        let query = Statement::from_sql_and_values(
            db.get_database_backend(),
            "SELECT winners, turn, end_reason FROM game_record WHERE game_id=$1 AND complete AND winners IS NOT NULL",
            [id.into()],
        );
        if let Some(row) = db.query_one_raw(query).await.unwrap() {
            let (gzip, _) = baylee_db::records::stored_pieces(db, id)
                .await
                .unwrap()
                .unwrap();
            let mut bytes = Vec::new();
            flate2::read::MultiGzDecoder::new(&gzip[..])
                .read_to_end(&mut bytes)
                .unwrap();
            let winners: Vec<i16> = row.try_get("", "winners").unwrap();
            let turn: i32 = row.try_get("", "turn").unwrap();
            return Stored {
                bytes,
                winners: winners
                    .into_iter()
                    .map(|n| u8::try_from(n).unwrap())
                    .collect(),
                turn: u32::try_from(turn).unwrap(),
                reason: row.try_get("", "end_reason").unwrap(),
            };
        }
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
}

pub(super) fn private(state: &GameState, seat: PlayerId, view: &PlayerView) {
    assert_eq!(view.seat, seat);
    assert_eq!(view.my_role, state.own_role(seat));
    assert_eq!(
        view.table.and_then(|t| t.final_traitor),
        state.final_traitor()
    );
    assert_eq!(view.table.and_then(|t| t.roles), state.traitor_table());
    let division = view.table.and_then(|t| t.division);
    for p in &state.players {
        assert_eq!(
            division.and_then(|d| d.team(p.id)),
            state.revealed_team(p.id)
        );
    }
    let hand = |owner, cards: &[baylee_view::HandObject]| {
        let ids = state.zones.list(ZoneLocation::Hand(owner));
        assert!(cards.iter().map(|card| card.id).eq(ids.iter().copied()));
    };
    hand(seat, &view.hand);
    for shown in &view.shared_hands {
        if shown.public {
            let actual = state.zones.list(ZoneLocation::Hand(shown.player));
            for card in &shown.cards {
                assert!(actual.contains(&card.id));
                assert!(state.hand_revealed(shown.player) || state.hand_card_revealed(card.id));
            }
        } else {
            let team = state.players[usize::from(seat.get())].team;
            let mate = state.players[usize::from(shown.player.get())].team;
            assert!(division.map_or_else(
                || team.is_some() && team == mate,
                |d| d.may_show(seat).contains(shown.player)
            ));
            assert!(!state.has_left(shown.player) && !state.has_left(seat));
            hand(shown.player, &shown.cards);
        }
    }
    for top in &view.library_tops {
        let library = state.zones.list(ZoneLocation::Library(top.owner));
        assert_eq!(library.last(), Some(&top.id));
        assert!(baylee_engine::casting::library_top_visible_to(
            state, seat, top.owner
        ));
    }
    if view.controls.is_empty() {
        assert!(view.controlled_hands.is_empty());
    }
}

// Compute the winning side from the survivors and the final reveal, without
// calling the engine's Victor::includes or the host's winning_seats.
fn winners(state: &GameState, game: GameType, result: GameResult) -> Vec<u8> {
    let all = || state.players.iter().map(|p| p.id);
    let live = |p| !state.has_left(p);
    if result.reason == EndReason::Draw {
        assert!(result.winner.is_none());
        return Vec::new();
    }
    let last = all().find(|&p| live(p)).expect("a survivor");
    let team = |p: PlayerId| state.players[usize::from(p.get())].team;
    let won = |p| match game {
        GameType::Duel | GameType::FreeForAll => live(p),
        GameType::Teams | GameType::TwoHeadedGiant | GameType::Emperor => team(p) == team(last),
        GameType::Star => live(p) && star_enemies(p).iter().all(|other| !live(other)),
        GameType::HiddenTeams => state.revealed_team(p) == state.revealed_team(last),
        GameType::Archenemy => live(PlayerId::new(0)) == (p == PlayerId::new(0)),
        GameType::Traitor => {
            let baron = state.traitor_table().unwrap().baron;
            let traitor = state.final_traitor().unwrap();
            let loyal = |id| id != traitor && id != baron;
            if live(baron) {
                !loyal(p)
            } else if all().any(|id| live(id) && loyal(id)) {
                loyal(p)
            } else {
                p == traitor
            }
        }
    };
    let expected = match game {
        GameType::Star => EndReason::Star,
        GameType::Duel | GameType::FreeForAll => EndReason::LastPlayerStanding,
        _ => EndReason::LastTeamStanding,
    };
    assert_eq!(result.reason, expected);
    let seats: Vec<_> = all().filter(|&p| won(p)).map(PlayerId::get).collect();
    assert!(!seats.is_empty());
    seats
}

pub(super) fn preset(bytes: &[u8]) -> Box<GamePreset> {
    let first = bytes.split(|b| *b == b'\n').next().unwrap();
    let Line::Header { preset, .. } = serde_json::from_slice(first).unwrap() else {
        panic!("missing header")
    };
    preset
}

pub(super) fn check(case: Case, id: &str, stored: &Stored, played: &Played, preset: &GamePreset) {
    let game = case.kind.game();
    assert_eq!(GameType::validate_seats(preset), Ok(game));
    assert_eq!(
        preset.seats.len(),
        if case.kind.limited() { 2 } else { case.seats }
    );
    assert_eq!(preset.house_rules.modes, case.modes());
    assert_eq!(played.shared, case.modes().same_deck);
    assert_eq!(
        !preset.house_rules.planar_deck.is_empty(),
        case.modes().planechase.is_some()
    );
    if played.shared {
        let first = &preset.seats[0];
        for seat in &preset.seats[1..] {
            assert_eq!(first.deck, seat.deck);
            assert_eq!(first.commanders, seat.commanders);
            assert_eq!(first.sideboard, seat.sideboard);
        }
    }
    assert!(!played.frames.is_empty());
    assert!(
        preset
            .seats
            .iter()
            .all(|s| s.starting_battlefield.len() == if case.modes().five_lands { 5 } else { 0 })
    );
    if preset.house_rules.loop_policy == LoopPolicy::Off {
        replay::<NoLoopDetection>(game, id, stored, played, preset);
    } else {
        replay::<DetectLoops>(game, id, stored, played, preset);
    }
}

fn replay<D: LoopDetection>(
    game: GameType,
    id: &str,
    stored: &Stored,
    played: &Played,
    preset: &GamePreset,
) {
    let exact = record::replay_exact_with_detection::<D>(&stored.bytes).expect("exact record");
    assert!(exact.ended);
    let Pending::GameOver(result) = *exact.engine.pending() else {
        panic!("no result")
    };
    assert_eq!(result, played.result);
    assert_eq!(stored.winners, winners(exact.engine.state(), game, result));
    assert_eq!(stored.turn, exact.engine.state().turn.number);
    let mut session = Session::<D>::with_detection(preset).unwrap();
    session.discard_frames();
    session.describe(id.into(), vec![String::new(); preset.seats.len()]);
    if let Some(payment) = baylee_engine_server::mana::payment() {
        session.set_mana_payment(payment);
    }
    let mut frames = played.frames.iter().peekable();
    let mut answered = vec![false; preset.seats.len()];
    let lines = serde_json::Deserializer::from_slice(&stored.bytes).into_iter::<Line>();
    for line in lines {
        while let Some((seq, frame)) = frames.next_if(|f| f.0 == session.seq()) {
            let seat = PlayerId::new(0);
            let expected = session.observe_view_with_context(seat);
            private(session.state(), seat, &expected);
            assert!(
                *frame == super::play::private_fields(&expected),
                "private fields changed at {seq}"
            );
        }
        match line.unwrap() {
            Line::Input {
                seat,
                by,
                action,
                hash,
                ..
            } => {
                let player = PlayerId::new(seat);
                answered[usize::from(seat)] = true;
                assert!(!matches!(action, PlayerAction::Concede));
                match by {
                    Source::Seat => {
                        session.act_slice(player, action, 0).unwrap();
                    }
                    Source::House => {
                        let (_, view) = session.view_for(player).expect("a house decision");
                        private(session.state(), player, &view);
                        session.pump_at_most(1);
                        assert_eq!(session.house_refusals(), 0, "decision {}", session.seq());
                    }
                    _ => panic!("a seat timed out: {by:?}"),
                }
                assert_eq!(
                    format!("{:016x}", session.snapshot_hash()),
                    hash,
                    "decision {}",
                    session.seq()
                );
            }
            Line::End {
                winners,
                reason,
                turn,
                ..
            } => {
                assert_eq!(winners, stored.winners);
                assert_eq!(turn, Some(stored.turn));
                assert_eq!(reason, stored.reason);
            }
            _ => {}
        }
    }
    assert!(frames.next().is_none(), "unmatched seat frame");
    assert!(answered.iter().all(|&a| a));
    assert_eq!(session.snapshot_hash(), exact.engine.snapshot_hash());
}
