//! A game picked up again after its server restarted (`GameSetup.resume_record`,
//! `docs/history/2026-12-30-proposals/games-survive-restarts.md`).

use super::record::{flush, pieces, play_a_little, unpacked};
use super::*;

/// The pieces as the gateway stores them: one gzip stream.
pub(super) fn packed(pieces: &[v1::GameRecordChunk]) -> Vec<u8> {
    pieces.iter().flat_map(|p| p.data.clone()).collect()
}

/// The setup a gateway sends an engine of `build` for a game it resumes.
pub(super) fn resume_on(
    runner: &mut EngineRunner,
    preset: &GamePreset,
    build: &str,
    record: Vec<u8>,
    pieces: u32,
) -> Vec<Envelope> {
    runner.handle(
        Envelope {
            msg: Some(v1::envelope::Msg::GameSetup(v1::GameSetup {
                execution: baylee_protocol::execution::Identity::native(
                    baylee_protocol::execution::Variant::StandardLoops,
                    build,
                    baylee_build::COMMIT,
                    u32::from(baylee_core::preset::AIProfile::GENERATION),
                )
                .to_metadata(),
                game_id: "g1".to_string(),
                preset_json: serde_json::to_vec(preset).expect("preset serializes"),
                seat_names: vec!["You".to_string(), "House".to_string()],
                resume_record: record,
                resume_pieces: pieces,
                ..Default::default()
            })),
        },
        &[],
    )
}

/// A ranked duel one gateway plays alone goes on from its record like any
/// other game. Nobody is on a clock until somebody is back, and whoever is
/// asked then has the whole time for that question again.
#[test]
fn a_ranked_duel_goes_on_from_its_record_with_a_fresh_clock_for_its_question() {
    let (mut live, mut resumed) = a_ranked_duel_after_a_restart(0);
    assert_eq!(
        resumed.session().unwrap().snapshot_hash(),
        live.session().unwrap().snapshot_hash()
    );
    assert_eq!(running(&resumed), [(0, crate::Deadline::Hold, 300)]);
    attach(&mut resumed, 0);
    attach(&mut resumed, 1);
    live.tell_time(0);
    let whole = resumed.session().unwrap().decision_timeout_secs();
    assert!(whole > 0);
    let clocks = running(&resumed);
    assert_eq!(clocks, running(&live), "as before the restart");
    assert!(
        !clocks.is_empty()
            && clocks
                .iter()
                .all(|&(_, what, secs)| what == crate::Deadline::Decide && secs == whole)
    );
}

fn running(runner: &EngineRunner) -> Vec<(u8, crate::Deadline, u32)> {
    let clocks = runner.clocks();
    let clocks = clocks.iter();
    clocks
        .map(|clock| (clock.seat.get(), clock.what, clock.secs))
        .collect()
}

/// A ranked duel, and the engine that goes on with it from `now`.
pub(super) fn a_ranked_duel_after_a_restart(now: u64) -> (EngineRunner, EngineRunner) {
    let mut preset = duel(0);
    preset.house_rules = baylee_core::preset::HouseRules::ranked_with_ai_seats(0);
    for seat in &mut preset.seats {
        seat.controller = baylee_core::preset::SeatController::Open;
    }
    let mut live = EngineRunner::new();
    let mut out = setup(&mut live, &preset);
    out.extend(sit(&mut live, 0));
    out.extend(sit(&mut live, 1));
    out.extend(flush(&mut live, 1));
    let stored = pieces(&out);
    let next = u32::try_from(stored.len()).unwrap();
    let mut resumed = EngineRunner::new();
    resumed.tell_time(now);
    let said = resume_on(
        &mut resumed,
        &preset,
        baylee_build::short(),
        packed(&stored),
        next,
    );
    assert_eq!(ended_with(&said), None);
    (live, resumed)
}

/// Both players of a ranked duel have five minutes from when their server is
/// back, however much sooner the other one was, and the first reads how long
/// the second is waited for. After that the table's window holds.
#[test]
fn a_player_who_comes_back_later_after_a_restart_does_not_lose_by_it() {
    use crate::Deadline;
    const READY: u64 = 1_800_000_000_000;
    let at = |secs: u64| READY + secs * 1_000;
    let (_, mut table) = a_ranked_duel_after_a_restart(READY);
    let window = table.session().unwrap().reconnect_window_secs();
    assert!(window < 280, "the table's own window is the shorter one");
    let asked = |runner: &EngineRunner, seat| {
        let clocks = running(runner).into_iter();
        clocks
            .filter(|&(of, ..)| of == seat)
            .map(|(_, what, secs)| (what, secs))
            .next()
    };

    table.tell_time(at(10));
    let first = attach(&mut table, 0);
    let seen = last_view(&first, 0).expect("a view").lost;
    assert_eq!(seen.len(), 1, "{seen:?}");
    assert_eq!(
        (seen[0].seat.get(), seen[0].remaining_ms),
        (1, Some(290_000))
    );
    table.tell_time(at(280));
    assert_eq!(asked(&table, 1), Some((Deadline::StandIn, 20)));
    // Far past the window, and still nobody has lost.
    let second = attach(&mut table, 1);
    assert_eq!(ended_with(&second), None);
    let view = last_view(&second, 0).expect("the first is told");
    assert!(view.lost.is_empty(), "{:?}", view.lost);
    let (what, _) = asked(&table, 1).expect("asked");
    assert_eq!(what, Deadline::Decide);
    // Gone again, the player is one who left.
    detach(&mut table, 1);
    assert_eq!(asked(&table, 1), Some((Deadline::StandIn, window)));

    // One who never comes loses when the five minutes are over.
    let (_, mut table) = a_ranked_duel_after_a_restart(READY);
    attach(&mut table, 0);
    table.tell_time(at(299));
    let mut clocks = table.clocks().into_iter();
    let clock = clocks.find(|clock| clock.seat.get() == 1).unwrap();
    assert_eq!((clock.what, clock.secs), (Deadline::StandIn, 1));
    let out = table.timeout(clock);
    let ended = out.iter().find_map(|frame| match &frame.msg {
        Some(v1::envelope::Msg::GameEnded(ended)) => Some(ended.winners.clone()),
        _ => None,
    });
    assert_eq!(ended, Some(vec![0]));

    // Where one was back and went, the table stays for the other.
    let (_, mut table) = a_ranked_duel_after_a_restart(READY);
    attach(&mut table, 0);
    table.tell_time(at(5));
    detach(&mut table, 0);
    assert_eq!(asked(&table, 0), Some((Deadline::Hold, 295)));
}

/// The game a few answers in, its record stored to the moment: the runner
/// and the pieces the gateway would hold.
fn a_game_with_its_record() -> (EngineRunner, GamePreset, Vec<v1::GameRecordChunk>) {
    let preset = duel(0);
    assert_ne!(
        preset.house_rules.loop_policy,
        baylee_core::preset::LoopPolicy::Off,
        "the duel plays under the loop detector, as `resume_on` names it"
    );
    let mut live = EngineRunner::new();
    let mut out = setup(&mut live, &preset);
    out.extend(sit(&mut live, 0));
    out.extend(play_a_little(&mut live, 12));
    out.extend(flush(&mut live, 1));
    let stored = pieces(&out);
    assert!(!stored.is_empty(), "the record was sent");
    (live, preset, stored)
}

fn ended_with(out: &[Envelope]) -> Option<String> {
    out.iter().find_map(|e| match &e.msg {
        Some(v1::envelope::Msg::GameEnded(ended)) => Some(ended.reason.clone()),
        _ => None,
    })
}

/// An engine started after its server restarted plays the stored record
/// again and is the game it was: the same state, the table open at once
/// for the seat that dials back (no curtain), the same answers taken from
/// there, and the record going on at the next piece, so the old pieces and
/// the new are one record that replays.
#[test]
fn a_restarted_engine_picks_the_game_up_where_its_record_ends() {
    let me = PlayerId::new(0);
    let (mut live, preset, stored) = a_game_with_its_record();
    let next = u32::try_from(stored.len()).unwrap();
    let mut resumed = EngineRunner::new();
    let said = resume_on(
        &mut resumed,
        &preset,
        baylee_build::short(),
        packed(&stored),
        next,
    );
    assert!(said.is_empty(), "nothing is said before a seat is back");
    assert_eq!(
        resumed.session().unwrap().snapshot_hash(),
        live.session().unwrap().snapshot_hash(),
        "the same game"
    );
    assert!(
        resumed
            .clocks()
            .iter()
            .all(|clock| clock.what == crate::Deadline::Hold),
        "nobody is at the table: only its hold runs, no question's clock"
    );

    let back = attach(&mut resumed, 0);
    assert!(
        frames(&back).iter().all(|(_, frame)| !matches!(frame,
            v1::envelope::Msg::ChoiceRequest(choice) if choice.decision_id.is_some()
        )),
        "a recovered table cannot attest the original requests"
    );
    assert!(
        back.iter().any(|e| matches!(
            &e.msg,
            Some(v1::envelope::Msg::SeatFrame(frame))
                if matches!(
                    <Envelope as prost::Message>::decode(frame.envelope.clone())
                        .ok()
                        .and_then(|inner| inner.msg),
                    Some(v1::envelope::Msg::Curtain(_))
                )
        )),
        "the table is open at once"
    );

    let mut later = Vec::new();
    for _ in 0..8 {
        if live.finished() {
            break;
        }
        let action = live
            .session()
            .and_then(|s| s.house_action(me))
            .expect("the player is asked");
        act(&mut live, 0, &action);
        later.extend(act(&mut resumed, 0, &action));
        assert_eq!(
            resumed.session().unwrap().snapshot_hash(),
            live.session().unwrap().snapshot_hash(),
            "both go on alike"
        );
    }
    later.extend(flush(&mut resumed, 2));
    let later = pieces(&later);
    assert_eq!(
        later.first().map(|p| p.seq),
        Some(next),
        "the record goes on at the next piece"
    );
    let mut whole = unpacked(&stored);
    whole.extend(unpacked(&later));
    let replayed = baylee_gamehost::record::replay(&whole).expect("old and new are one record");
    assert_eq!(
        replayed.engine.snapshot_hash(),
        resumed.session().unwrap().snapshot_hash()
    );
}

/// A record is resumed only by the artifact that played it: another build
/// could make the same inputs a different game. The engine says so and ends
/// the game, as a game whose engine is gone ends today.
#[test]
fn a_record_another_build_played_is_not_resumed() {
    let (_, preset, stored) = a_game_with_its_record();
    let next = u32::try_from(stored.len()).unwrap();
    let mut other = EngineRunner::new();
    let said = resume_on(&mut other, &preset, "0.0.0+other", packed(&stored), next);
    assert_eq!(
        ended_with(&said).as_deref(),
        Some("the stored record does not resume on this engine")
    );
    assert!(other.session().is_none());
}

/// What is not a stored record of a game that goes on is refused, never
/// half-built: bytes that do not unpack, and the record of a game that is
/// over.
#[test]
fn a_record_that_cannot_go_on_is_refused() {
    let (_, preset, _) = a_game_with_its_record();
    let mut runner = EngineRunner::new();
    let said = resume_on(
        &mut runner,
        &preset,
        baylee_build::short(),
        b"not gzip".to_vec(),
        1,
    );
    assert_eq!(
        ended_with(&said).as_deref(),
        Some("the stored record does not unpack")
    );

    let mut live = EngineRunner::new();
    let mut out = setup(&mut live, &preset);
    out.extend(sit(&mut live, 0));
    out.extend(act(&mut live, 0, &PlayerAction::Concede));
    assert!(live.finished(), "the game is over");
    let over = pieces(&out);
    let mut runner = EngineRunner::new();
    let said = resume_on(
        &mut runner,
        &preset,
        baylee_build::short(),
        packed(&over),
        u32::try_from(over.len()).unwrap(),
    );
    assert_eq!(
        ended_with(&said).as_deref(),
        Some("the stored record is of a game that is over")
    );
}

/// A flush with `hold` is the gateway stopping: once answered, the game
/// moves no more. An answer is not taken, no clock runs, the house does
/// not play, and the record the gateway was sent stays the whole game, so a
/// restart resumes exactly what the players last saw. Another flush is
/// still answered.
#[test]
fn a_held_game_moves_no_more() {
    let me = PlayerId::new(0);
    let preset = duel(30);
    let mut runner = EngineRunner::new();
    let mut out = setup(&mut runner, &preset);
    out.extend(sit(&mut runner, 0));
    out.extend(play_a_little(&mut runner, 6));
    let hash = runner.session().unwrap().snapshot_hash();
    let held = runner.handle(
        Envelope {
            msg: Some(v1::envelope::Msg::FlushRecord(v1::FlushRecord {
                game_id: "g1".to_string(),
                nonce: 5,
                hold: true,
            })),
        },
        &[],
    );
    assert!(
        held.iter()
            .any(|e| matches!(&e.msg, Some(v1::envelope::Msg::RecordFlushed(f)) if f.nonce == 5)),
        "the stop's ask is answered"
    );
    let action = runner
        .session()
        .and_then(|s| s.house_action(me))
        .expect("the seat is asked");
    assert!(
        act(&mut runner, 0, &action).is_empty(),
        "no answer is taken"
    );
    assert!(runner.clocks().is_empty(), "no clock runs");
    assert!(!runner.needs_pump(), "the house does not play");
    assert_eq!(runner.record_deadline(), None, "no piece is due");
    assert_eq!(runner.session().unwrap().snapshot_hash(), hash);
    assert!(
        flush(&mut runner, 6)
            .iter()
            .any(|e| matches!(&e.msg, Some(v1::envelope::Msg::RecordFlushed(f)) if f.nonce == 6)),
        "another flush is still answered"
    );
}
