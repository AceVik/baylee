use super::administrators::Administrator;
use super::*;

// ---- spectators (`docs/protocol/watching.md` §"Spectators
// (protocol 26)")

fn spectators(runner: &mut EngineRunner, count: u32, joined: bool) -> Vec<Envelope> {
    audience(runner, count, 0, joined)
}

/// The gateway's word on who watches: `count` everybody is told of and
/// `unseen` nobody is.
fn audience(runner: &mut EngineRunner, count: u32, unseen: u32, joined: bool) -> Vec<Envelope> {
    let changed = v1::SpectatorsChanged {
        count,
        joined,
        unseen,
        ..v1::SpectatorsChanged::default()
    };
    let msg = Some(v1::envelope::Msg::SpectatorsChanged(changed));
    runner.handle(Envelope { msg }, &[])
}

/// The inner messages of every spectator frame.
fn watched(out: &[Envelope]) -> Vec<v1::envelope::Msg> {
    out.iter()
        .filter_map(|env| match &env.msg {
            Some(v1::envelope::Msg::SpectatorFrame(frame)) => {
                <Envelope as prost::Message>::decode(&frame.envelope[..])
                    .ok()?
                    .msg
            }
            _ => None,
        })
        .collect()
}

#[test]
fn ranked_visits_leave_the_record_clocks_hashes_and_result_unchanged() {
    use super::record::{pieces, unpacked};
    use baylee_core::preset::HouseRules;
    use v1::envelope::Msg;

    let mut preset = two_humans(0);
    preset.house_rules = HouseRules::ranked();
    let mut alone = EngineRunner::new();
    let mut visited = EngineRunner::new();
    let start = |runner: &mut EngineRunner| {
        let mut out = setup_accounts(runner, &preset, vec![true; 2]);
        out.extend(sit(runner, 0));
        out.extend(sit(runner, 1));
        out
    };
    let mut a = start(&mut alone);
    let mut b = start(&mut visited);
    for step in 0..=32 {
        match step {
            0 | 7 | 17 => b.extend(spectators(&mut visited, 1, true)),
            12 => b.extend(spectators(&mut visited, 0, false)),
            _ => {}
        }
        assert_eq!(alone.clocks(), visited.clocks());
        let game = alone.session().unwrap();
        assert_eq!(
            game.snapshot_hash(),
            visited.session().unwrap().snapshot_hash()
        );
        let seat = game.awaiting_seat().unwrap();
        let answer = if step == 32 {
            PlayerAction::Concede
        } else {
            game.timeout_action(seat).unwrap()
        };
        a.extend(act(&mut alone, u32::from(seat.get()), &answer));
        b.extend(act(&mut visited, u32::from(seat.get()), &answer));
    }
    assert!(alone.finished() && visited.finished());
    assert_eq!(alone.clocks(), visited.clocks());
    let stored = pieces(&a);
    assert!(stored.last().unwrap().last);
    assert_eq!(stored, pieces(&b));
    let replay = baylee_gamehost::record::replay(&unpacked(&stored)).unwrap();
    assert_eq!(replay.checked, baylee_gamehost::record::Checked::Exact);
    for runner in [&alone, &visited] {
        assert_eq!(
            replay.engine.snapshot_hash(),
            runner.session().unwrap().snapshot_hash()
        );
    }
    let result = |out: &[Envelope]| {
        out.iter()
            .filter(|env| matches!(&env.msg, Some(Msg::GameEnded(end)) if end.winners.len() == 1 && end.turn > 0))
            .map(prost::Message::encode_to_vec)
            .collect::<Vec<_>>()
    };
    assert_eq!(result(&a).len(), 1);
    assert_eq!(result(&a), result(&b));
    assert!(
        watched(&b)
            .iter()
            .any(|m| matches!(m, Msg::ChoiceRequest(_)))
    );
}

/// A spectator who arrives before the curtain is sent the public table and
/// an open curtain at once, and the curtain still waits for the seats and
/// only for them.
#[test]
fn a_spectator_is_never_waited_for() {
    let mut runner = EngineRunner::new();
    setup(&mut runner, &two_humans(600));
    let out = spectators(&mut runner, 1, true);
    let msgs = watched(&out);
    assert!(matches!(
        msgs.first(),
        Some(v1::envelope::Msg::GameStatic(_))
    ));
    assert!(
        msgs.iter()
            .any(|m| matches!(m, v1::envelope::Msg::StateDelta(_)))
    );
    assert!(matches!(msgs.last(), Some(v1::envelope::Msg::Curtain(_))));
    assert!(
        !msgs
            .iter()
            .any(|m| matches!(m, v1::envelope::Msg::ChoiceRequest(_))),
        "a spectator is asked nothing"
    );
    assert!(
        runner.curtain_pending(),
        "a spectator does not open the table"
    );
    sit(&mut runner, 0);
    let up = sit(&mut runner, 1);
    assert!(!runner.curtain_pending(), "the seats alone open it");
    assert!(
        !watched(&up).is_empty(),
        "the pump that opens the table tells the spectators"
    );
    assert!(runner.clocks().len() <= 2, "no clock is a spectator's");
}

/// Every attached seat is told how many watch, and a seat that attaches
/// later is told the number with its table.
#[test]
fn seats_are_told_how_many_watch() {
    let mut runner = EngineRunner::new();
    setup(&mut runner, &two_humans(600));
    sit(&mut runner, 0);
    let out = spectators(&mut runner, 2, true);
    assert!(frames(&out).iter().any(
        |(seat, m)| *seat == 0 && matches!(m, v1::envelope::Msg::Spectators(s) if s.count == 2)
    ));
    assert!(
        watched(&out)
            .iter()
            .any(|m| matches!(m, v1::envelope::Msg::Spectators(s) if s.count == 2))
    );
    let later = attach(&mut runner, 1);
    assert!(frames(&later).iter().any(
        |(seat, m)| *seat == 1 && matches!(m, v1::envelope::Msg::Spectators(s) if s.count == 2)
    ));
}

/// An action in no seat's name, as a spectator's would be if anything ever
/// forwarded one, moves nothing and is answered to nobody.
#[test]
fn an_action_from_no_seat_is_refused() {
    let mut runner = EngineRunner::new();
    setup(&mut runner, &two_humans(600));
    sit(&mut runner, 0);
    sit(&mut runner, 1);
    spectators(&mut runner, 1, true);
    let seq = runner.session().expect("a game").seq();
    let spectator = u32::from(baylee_gamehost::view::SPECTATOR.get());
    let out = act(&mut runner, spectator, &PlayerAction::MulliganKeep);
    assert_eq!(
        runner.session().expect("a game").seq(),
        seq,
        "nothing moved"
    );
    assert!(frames(&out).is_empty(), "{:?}", said(&out));
    assert!(watched(&out).is_empty());
}

/// One of `unseen` arrived beside `count` spectators, or fell behind. They want
/// the public table and no more.
fn unseen_joins(runner: &mut EngineRunner, count: u32, unseen: u32) -> Vec<Envelope> {
    administrators::unseen_joins(runner, count, unseen, false)
}

/// An administrator ends the game.
fn close(runner: &mut EngineRunner) -> Vec<Envelope> {
    let order = v1::CloseGame {
        game_id: "g1".into(),
        reason: "over".into(),
    };
    let msg = Some(v1::envelope::Msg::CloseGame(order));
    runner.handle(Envelope { msg }, &[])
}

/// The spectators' frames, or with `unseen` those for the unseen alone.
fn stream(out: &[Envelope], unseen: bool) -> Vec<bytes::Bytes> {
    out.iter()
        .filter_map(|env| match &env.msg {
            Some(v1::envelope::Msg::SpectatorFrame(frame)) if frame.unseen == unseen => {
                Some(frame.envelope.clone())
            }
            _ => None,
        })
        .collect()
}

/// Everything the gateway hands to the unseen: their own frames, and the
/// spectators' as well.
fn for_the_unseen(out: &[Envelope]) -> Vec<bytes::Bytes> {
    out.iter()
        .filter_map(|env| match &env.msg {
            Some(v1::envelope::Msg::SpectatorFrame(frame)) => Some(frame.envelope.clone()),
            _ => None,
        })
        .collect()
}

/// What leaves the engine for anybody but the unseen, byte for byte: the
/// seats' frames, the record, the end, and the spectators' stream.
fn for_everybody_else(out: &[Envelope]) -> Vec<Vec<u8>> {
    out.iter()
        .filter(|env| match &env.msg {
            Some(v1::envelope::Msg::SpectatorFrame(frame)) => !frame.unseen,
            _ => true,
        })
        .map(prost::Message::encode_to_vec)
        .collect()
}

/// The views a watcher's frames leave it with, one after another.
#[derive(Default)]
struct Watcher {
    /// The most spectators the table was ever told of.
    counted: u32,
    reader: baylee_view::ViewReader,
    views: Vec<baylee_view::PlayerView>,
}

impl Watcher {
    fn read(&mut self, frames: &[bytes::Bytes]) {
        for frame in frames {
            let msg = <Envelope as prost::Message>::decode(&frame[..])
                .unwrap()
                .msg;
            match msg {
                Some(v1::envelope::Msg::StateDelta(delta)) => {
                    let view = self.reader.read(&delta.view_frame).expect("the frame fits");
                    self.views.push(view.expect("a view").clone());
                }
                Some(v1::envelope::Msg::Spectators(told)) => {
                    assert!(
                        told.count <= self.counted,
                        "a watcher nobody may count is counted"
                    );
                }
                _ => {}
            }
        }
    }
}

/// One spectator more comes while the unseen one is there, and goes again: they
/// are told what they would be told without them, and so is everybody after.
fn a_spectator_comes_and_goes(
    alone: &mut EngineRunner,
    beside: &mut EngineRunner,
    watcher: &mut Watcher,
    spectators: u32,
) {
    let now = spectators + 1;
    watcher.counted = now;
    let a = audience(alone, now, 0, true);
    let b = audience(beside, now, 1, true);
    assert!(!stream(&a, false).is_empty());
    assert_eq!(for_everybody_else(&a), for_everybody_else(&b));
    watcher.read(&for_the_unseen(&b));
    let a = audience(alone, spectators, 0, false);
    let b = audience(beside, spectators, 1, false);
    assert_eq!(for_everybody_else(&a), for_everybody_else(&b));
    watcher.read(&for_the_unseen(&b));
    let turn = alone
        .session()
        .and_then(baylee_gamehost::Session::awaiting_seat)
        .expect("somebody is asked");
    let answer = alone
        .session()
        .and_then(|s| s.timeout_action(turn))
        .expect("an answer");
    let a = act(alone, u32::from(turn.get()), &answer);
    let b = act(beside, u32::from(turn.get()), &answer);
    assert_eq!(for_everybody_else(&a), for_everybody_else(&b));
    watcher.read(&for_the_unseen(&b));
    let table = beside.session().unwrap().spectator_view();
    assert_eq!(
        watcher.views.last(),
        Some(&table.into_player_view(PlayerId::new(0))),
        "the unseen one lost the table with the spectator"
    );
}

/// A watcher nobody is told of (`SpectatorsChanged.unseen`): the same game
/// played beside one without a watcher sends the seats, the record and the
/// spectators the same bytes, answer by answer, and a seat that sits down
/// later as well. The watcher is sent the public table all the while and
/// reads the same views the spectators do. So it is when the watcher asked for
/// everything and is sent the hidden cards beside it.
#[test]
fn an_unseen_watcher_changes_no_byte_for_anybody_else() {
    for (spectators, everything) in [(0, false), (1, false), (0, true), (1, true)] {
        let public = spectators > 0;
        let mut alone = EngineRunner::new();
        let mut beside = EngineRunner::new();
        for runner in [&mut alone, &mut beside] {
            setup(runner, &two_humans(600));
            sit(runner, 0);
            audience(runner, spectators, 0, public);
        }
        let mut watcher = Watcher {
            counted: spectators,
            ..Watcher::default()
        };
        let mut administrator = Administrator::default();
        let joined = administrators::unseen_joins(&mut beside, spectators, 1, everything);
        administrator.listen(&mut beside);
        assert_eq!(administrator.frames.len(), usize::from(everything));
        assert!(
            for_everybody_else(&joined).is_empty(),
            "arriving is said to somebody: {:?}",
            said(&joined)
        );
        let first = stream(&joined, true);
        assert!(matches!(
            <Envelope as prost::Message>::decode(&first[0][..])
                .unwrap()
                .msg,
            Some(v1::envelope::Msg::GameStatic(_))
        ));
        watcher.read(&first);
        assert_eq!(watcher.views.len(), 1, "the table as it stands");

        let (a, b) = (sit(&mut alone, 1), sit(&mut beside, 1));
        assert_eq!(for_everybody_else(&a), for_everybody_else(&b));
        watcher.read(&for_the_unseen(&b));
        let mut answers = 0;
        for turn in 0..60 {
            let seat = u8::try_from(turn % 2).unwrap();
            let Some(answer) = alone
                .session()
                .and_then(|s| s.timeout_action(PlayerId::new(seat)))
            else {
                continue;
            };
            answers += 1;
            let a = act(&mut alone, u32::from(seat), &answer);
            let b = act(&mut beside, u32::from(seat), &answer);
            assert_eq!(
                for_everybody_else(&a),
                for_everybody_else(&b),
                "answer {turn} is told differently with a watcher"
            );
            watcher.read(&for_the_unseen(&b));
            administrator.listen(&mut beside);
            // One that fell behind is brought up again, which nobody notices.
            if turn % 9 == 5 {
                let again = administrators::unseen_joins(&mut beside, spectators, 1, everything);
                administrator.listen(&mut beside);
                assert!(for_everybody_else(&again).is_empty());
                let held = watcher.views.last().cloned();
                watcher.read(&stream(&again, true));
                assert_eq!(watcher.views.last(), held.as_ref(), "the same table");
            }
            assert_eq!(
                watcher.views.last(),
                Some(
                    &beside
                        .session()
                        .unwrap()
                        .spectator_view()
                        .into_player_view(PlayerId::new(0))
                ),
                "answer {turn} left the watcher behind"
            );
        }
        assert!(answers > 20, "{answers} answers");
        assert_eq!(administrator.frames.len() > 20, everything);
        assert_eq!(
            alone.session().unwrap().snapshot_hash(),
            beside.session().unwrap().snapshot_hash()
        );
        a_spectator_comes_and_goes(&mut alone, &mut beside, &mut watcher, spectators);

        let gone = audience(&mut beside, spectators, 0, false);
        assert!(gone.is_empty(), "leaving is said to nobody");
        // The game goes on as the other does after the watcher left, too.
        let (a, b) = (close(&mut alone), close(&mut beside));
        assert_eq!(for_everybody_else(&a), for_everybody_else(&b));
    }
}

/// Nobody's hand, library or face-down card is in what an unseen watcher is
/// sent: its frames hold the public view and nothing beside it.
#[test]
fn an_unseen_watcher_is_sent_the_public_view_and_no_question() {
    let mut runner = EngineRunner::new();
    setup(&mut runner, &two_humans(600));
    sit(&mut runner, 0);
    sit(&mut runner, 1);
    let joined = unseen_joins(&mut runner, 0, 1);
    let mut watcher = Watcher::default();
    watcher.read(&stream(&joined, true));
    let view = watcher.views.last().expect("a table");
    assert!(view.hand.is_empty(), "a hand reached a watcher");
    assert!(
        view.seats.iter().all(|seat| seat.hand_count > 0),
        "both players hold one"
    );
    assert!(
        !watched(&joined)
            .iter()
            .any(|m| matches!(m, v1::envelope::Msg::ChoiceRequest(_))),
        "a watcher is asked nothing"
    );
}

/// Beside a spectator everybody is told of, the seats hear of that one
/// alone, and only when that number moves.
#[test]
fn seats_are_told_the_public_number_and_only_when_it_moves() {
    let mut runner = EngineRunner::new();
    setup(&mut runner, &two_humans(600));
    sit(&mut runner, 0);
    let told = |out: &[Envelope]| -> Vec<u32> {
        frames(out)
            .into_iter()
            .filter_map(|(_, m)| match m {
                v1::envelope::Msg::Spectators(s) => Some(s.count),
                _ => None,
            })
            .collect()
    };
    let none = [0_u32; 0];
    assert_eq!(told(&audience(&mut runner, 1, 0, true)), [1]);
    assert_eq!(told(&unseen_joins(&mut runner, 1, 2)), none);
    assert_eq!(told(&audience(&mut runner, 1, 1, false)), none);
    // A spectator who fell behind is brought up without a word to the seats.
    let again = audience(&mut runner, 1, 1, true);
    assert_eq!(told(&again), none);
    assert!(!stream(&again, false).is_empty());
    let later = attach(&mut runner, 1);
    assert_eq!(told(&later), [1], "a seat that arrives is told the same");
    assert_eq!(told(&audience(&mut runner, 0, 1, false)), [0, 0]);
    // The unseen one is still sent the game after the last spectator left.
    let up = sit(&mut runner, 1);
    assert!(!stream(&up, true).is_empty());
    assert!(stream(&up, false).is_empty(), "and nobody else is");
}
