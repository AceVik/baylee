//! Watchers nobody is told of have a stream of their own while no spectator is
//! there (`docs/protocol/watching.md` §"Watching as an administrator"), and it
//! leaves nothing behind: not in the log, not in the record.

use super::*;
use crate::view::SPECTATOR;
use baylee_view::{AdministratorReader, AdministratorSender, LogEntry, LogEvent, LogTail};

/// Who watches a table.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Watched {
    ByNobody,
    Unseen,
    /// By one of the unseen who asked for everything.
    Everything,
    ByASpectator,
}

/// A recorded table of the house alone, so that no seat's frames settle what
/// the log says: only a watcher could.
fn house_table(by: Watched) -> Session {
    let mut preset = test_preset();
    for seat in &mut preset.seats {
        seat.controller = SeatController::Ai(AIProfile::default());
    }
    let mut session = Session::new_recorded(&preset, "test").expect("session builds");
    match by {
        Watched::ByNobody => {}
        Watched::Unseen | Watched::Everything => {
            session.set_unseen(1);
            session.unseen_snapshot();
        }
        Watched::ByASpectator => {
            session.set_spectators(1);
            session.spectator_snapshot();
        }
    }
    session
}

/// The whole log as a watcher may read it.
fn public_log(session: &Session) -> Vec<LogEntry> {
    session.log.told(SPECTATOR, 0, session.log.len())
}

/// Puts what `frames` tell of the log into `book`, as a client does: from
/// where a tail starts.
fn read(book: &mut Vec<LogEntry>, frames: &[Envelope]) -> Option<u32> {
    let mut from = None;
    for frame in frames {
        if let Some(v1::envelope::Msg::StateDelta(delta)) = &frame.msg
            && !delta.log.is_empty()
        {
            let tail: LogTail = baylee_core::wire::decode(&delta.log).expect("a tail");
            assert!(tail.from as usize <= book.len(), "a gap in the log");
            book.truncate(tail.from as usize);
            book.extend(tail.entries);
            from = Some(tail.from);
        }
    }
    from
}

/// Reads the administrators' next frame, and says whether there was one. A
/// frame of its own reads as a whole table with both hands in it.
fn shown_everything(session: &Session, sent: &mut AdministratorSender) -> bool {
    let whole = session
        .administrator_envelope(&mut AdministratorSender::default(), &[])
        .expect("the first frame says everything");
    let Some(v1::envelope::Msg::AdministratorTable(table)) = whole.msg else {
        panic!("not an administrator's table");
    };
    let mut reader = AdministratorReader::default();
    let view = reader
        .read(table.layout, &table.frame)
        .expect("it reads")
        .expect("it begins a stream");
    assert_eq!(view.seats.len(), 2);
    for seat in &view.seats {
        assert!(
            seat.library.len() > 20,
            "a library of {}",
            seat.library.len()
        );
    }
    assert!(view.seats.iter().any(|seat| !seat.hand.is_empty()));
    session.administrator_envelope(sent, &[]).is_some()
}

/// The record of a game somebody followed unseen is the record of the game
/// nobody followed, byte for byte, and so is its log. A spectator's is not,
/// which is what makes this a test: being told seals the log.
#[test]
fn an_unseen_watcher_leaves_no_trace_in_the_record() {
    let played = |by| {
        let mut session = house_table(by);
        let mut told = 0;
        let (mut sent, mut hidden) = (AdministratorSender::default(), 0);
        for _ in 0..200 {
            told += session.pump_slice(1).len();
            if by == Watched::Everything {
                hidden += usize::from(shown_everything(&session, &mut sent));
            }
            if !session.needs_pump() {
                break;
            }
        }
        assert_eq!(told > 0, by != Watched::ByNobody, "who is told");
        assert_eq!(hidden > 20, by == Watched::Everything, "{hidden} frames");
        (
            public_log(&session),
            session.log.sealed(),
            session.snapshot_hash(),
            session.take_record(),
        )
    };
    let nobody = played(Watched::ByNobody);
    assert!(nobody.0.len() > 20, "{} lines", nobody.0.len());
    assert!(played(Watched::Unseen) == nobody, "a trace of the unseen");
    let everything = played(Watched::Everything);
    assert!(everything == nobody, "a trace of who sees the hands");
    let spectator = played(Watched::ByASpectator);
    assert_ne!(spectator.1, nobody.1);
    assert!(spectator.3 != nobody.3, "a spectator settles the log");
}

/// A line the unseen were told may still take a repeat in, since telling them
/// settled nothing. Then they are told it again, and read the log everybody
/// else reads.
#[test]
fn an_unseen_watcher_is_told_a_line_again_when_a_repeat_folds_into_it() {
    let loses = |old| LogEvent::Life {
        player: PlayerId::new(0),
        old,
        new: old - 1,
    };
    let mut alone = house_table(Watched::ByNobody);
    let mut followed = house_table(Watched::Unseen);
    let mut book = Vec::new();
    read(&mut book, &followed.unseen_snapshot());
    let before = book.len();
    for old in [20, 19, 18] {
        alone.log.note(loses(old));
        followed.log.note(loses(old));
        let from = read(&mut book, &followed.unseen_envelopes());
        assert_eq!(from, u32::try_from(before).ok(), "from the line that grew");
        assert_eq!(book, public_log(&followed));
        assert_eq!(public_log(&followed), public_log(&alone));
    }
    assert_eq!(book.len(), before + 1, "one line for three losses");
    // And nothing twice when nothing changed.
    assert_eq!(read(&mut book, &followed.unseen_envelopes()), None);

    let mut watched = house_table(Watched::ByASpectator);
    for old in [20, 19, 18] {
        watched.log.note(loses(old));
        watched.spectator_envelopes();
    }
    assert_eq!(public_log(&watched).len(), before + 3, "told, so settled");
}
