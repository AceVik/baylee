//! This client's own records, listed, opened and put away beside the frames:
//! a page's store answers later, and a computer's disk may be slow.

use std::task::Poll;

use bevy::tasks::futures_lite::future::poll_once;
use bevy::tasks::{ConditionalSendFuture, IoTaskPool, Task, TaskPool, block_on};

#[allow(clippy::wildcard_imports)] // the replays' own vocabulary
use super::*;
use crate::replay::local;
use crate::settings::Refused;

/// What is read or moved at the moment.
#[derive(Default)]
pub(super) struct UnderWay {
    list: Option<Task<Vec<Entry>>>,
    /// The record a replay waits for, by its file.
    record: Option<(String, Task<Option<Vec<u8>>>)>,
    moves: Vec<Task<Result<(), Refused>>>,
}

fn beside<T: Send + 'static>(work: impl ConditionalSendFuture<Output = T> + 'static) -> Task<T> {
    // An app has made the pool already; a system run alone in a test has not.
    IoTaskPool::get_or_init(TaskPool::new).spawn(work)
}

fn arrived<T>(task: &mut Task<T>) -> Option<T> {
    block_on(poll_once(task))
}

/// Reads the list, and takes it in once it is there. A record on its way
/// into the archive or out of it is in neither folder or in both: the list
/// waits for it.
pub(super) fn read(state: &mut ResMut<LobbyState>) {
    let (build, you) = (
        baylee_build::short().to_string(),
        ReplayPhrase::You.text(state.lobby.lang()).to_string(),
    );
    // Asking is no change: nothing is drawn anew for it.
    let under_way = &mut state.bypass_change_detection().replays.under_way;
    if !under_way.moves.is_empty() {
        return;
    }
    let list = under_way
        .list
        .get_or_insert_with(|| beside(local::entries(build, you)));
    let Some(entries) = arrived(list) else {
        return;
    };
    under_way.list = None;
    state.replays.library.set_local(entries);
    state.replays.local_read = true;
}

/// Puts the record `file` away or brings it back.
pub(super) fn put_away(state: &mut LobbyState, file: &str, archived: bool) {
    let moved = beside(local::archive(file.to_owned(), archived));
    state.replays.under_way.moves.push(moved);
}

/// Says why a record stayed where it was, and reads the list again.
pub(super) fn hear_moves(state: &mut ResMut<LobbyState>) {
    if state.replays.under_way.moves.is_empty() {
        return;
    }
    let mut why = None;
    let moves = &mut state.bypass_change_detection().replays.under_way.moves;
    moves.retain_mut(|moved| match arrived(moved) {
        Some(Err(refused)) => {
            why = Some(refused);
            false
        }
        Some(Ok(())) => false,
        None => true,
    });
    if let Some(why) = why {
        let lang = state.lobby.lang();
        let why = ReplayPhrase::Failed.fill(lang, &[&why.words(lang)]);
        refused(state, why);
    }
}

/// The record `file`, once it is read; nothing when there is no such record.
pub(super) fn record(state: &mut ResMut<LobbyState>, file: &str) -> Poll<Option<Vec<u8>>> {
    let reading = &mut state.bypass_change_detection().replays.under_way.record;
    if reading.as_ref().is_none_or(|(of, _)| of != file) {
        *reading = Some((file.to_owned(), beside(local::read(file.to_owned()))));
    }
    let Some(bytes) = reading.as_mut().and_then(|(_, task)| arrived(task)) else {
        return Poll::Pending;
    };
    *reading = None;
    Poll::Ready(bytes)
}
