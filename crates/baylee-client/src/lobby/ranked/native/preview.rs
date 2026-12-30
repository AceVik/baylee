//! Automatically preview just the deck on the private ranked desk. The same
//! account worker performs one debounced query per saved revision. Neither
//! painting the picker nor typing a search requests any other deck's rating.
use super::{Error, Format, LobbyState, Worker, central, deck};
use crate::lobby::central::decks::rated::{RatedCards, rating_pool};
use baylee_account::ranked::{DeckPreview, PoolEntry, PreviewSource, QueueState};
use std::{
    sync::{Arc, Mutex},
    time::Duration,
};
use uuid::Uuid;
use web_time::Instant;

#[derive(Clone, Copy)]
struct Query {
    generation: u64,
    format: Format,
    source: deck::Source,
}

type Pool = Arc<[PoolEntry]>;
type Answer = (u64, Pool, DeckPreview);
type Inbox = Arc<Mutex<Option<(Query, Result<Answer, Error>)>>>;

pub(super) fn for_frozen(worker: &Worker, frozen: &deck::Frozen) -> Option<DeckPreview> {
    let (format, _, preview) = worker.preview?;
    (format == frozen.deck.format && worker.preview_jobs.shown == Some(frozen.version))
        .then_some(preview)
}

/// Keep an in-flight read for this deck when the owner joins immediately.
pub(crate) fn matches_deck(state: &LobbyState, format: Format, id: Uuid) -> bool {
    state
        .ranked_net
        .preview_jobs
        .target
        .is_some_and(|(cached_format, source)| cached_format == format && source.id() == id)
}

#[derive(Default)]
pub(super) struct Jobs {
    generation: u64,
    wanted: Option<(Instant, Query)>,
    live: Option<Inbox>,
    shown: Option<(Uuid, u64)>,
    /// Also retained on failure. Only an explicit retry or a new selection
    /// may retry a failed read; never spin on a rejected deck every frame.
    target: Option<(Format, deck::Source)>,
}

pub(crate) fn clear_preview(state: &mut LobbyState) {
    clear(&mut state.ranked_net);
}

pub(super) fn clear(worker: &mut Worker) {
    worker.preview_jobs.generation = worker.preview_jobs.generation.wrapping_add(1);
    worker.preview_jobs.shown = None;
    worker.preview_jobs.wanted = None;
    worker.preview_jobs.target = None;
    if worker.preview.take().is_some() || worker.preview_busy || worker.preview_error.is_some() {
        worker.preview_busy = false;
        worker.preview_error = None;
        worker.changed();
    }
}

fn show(worker: &mut Worker, source: deck::Source, value: DeckPreview) {
    worker.preview = Some((value.format, source.id(), value));
    worker.preview_jobs.target = Some((value.format, source));
    worker.preview_jobs.shown = Some(source.version());
}

/// Central's receipt already holds the new rating. Bind it to the played
/// cards before releasing the frozen deck, and to the desk where the shelf
/// still holds them. A different device's receipt or a missing binding
/// falls back to the usual fresh read.
pub(super) fn settle(worker: &mut Worker, queue: &QueueState) {
    let QueueState::Finished { format, .. } = queue else {
        return;
    };
    // Supersede any outstanding pre-game preview, including for a list
    // whose revision has not changed. Identical pools may share the rating.
    clear(worker);
    let played = played(worker, queue);
    let now = Instant::now();
    worker.room_ratings.settled(
        *format,
        played
            .as_ref()
            .map(|(frozen, value)| (&frozen.rating_pool, *value)),
        now,
    );
    if let Some((frozen, value)) = played
        && let Some(handle) = &worker.session
    {
        let (id, revision) = frozen.version;
        let cards = RatedCards::of(*format, &frozen.rating_pool);
        handle.learn_deck_cards(id, revision, cards);
        if handle.listed_deck_revision(id) == Ok(revision) {
            show(worker, deck::Source::at_revision(id, revision), value);
        }
    }
}

/// The frozen deck this worker entered the settled match with, and the
/// rating the receipt gives it.
fn played(worker: &Worker, receipt: &QueueState) -> Option<(Arc<deck::Frozen>, DeckPreview)> {
    let QueueState::Finished {
        key,
        match_id,
        seat,
        format,
        deck,
        ..
    } = receipt
    else {
        return None;
    };
    let QueueState::Assigned {
        key: ticket,
        assignment,
    } = &worker.queue
    else {
        return None;
    };
    let (frozen_ticket, frozen) = worker.frozen.as_ref()?;
    if key != ticket
        || key != frozen_ticket
        || worker.played != Some(*match_id)
        || assignment.match_id != *match_id
        || assignment.seat != *seat
        || assignment.format != *format
        || frozen.deck.format != *format
        || frozen.digest != assignment.deck
        || !worker.session.as_ref().is_some_and(|handle| {
            handle.is_active() && handle.public_id == Some(assignment.account)
        })
    {
        return None;
    }
    let compared_copies = frozen
        .rating_pool
        .iter()
        .try_fold(0_u16, |n, entry| n.checked_add(entry.copies))?;
    let value = DeckPreview {
        format: *format,
        source: PreviewSource::Recorded,
        elo: deck.elo,
        rank: deck.after,
        placement_games: deck.placement_games,
        edit_loss: 0,
        changed_copies: 0,
        compared_copies,
    };
    Some((Arc::clone(frozen), value))
}

pub(crate) fn preview(state: &mut LobbyState) {
    let handle = state.central_handle().filter(central::Handle::is_active);
    state.ranked_net.session(handle);
    request(state, true);
}

pub(super) fn follow(state: &mut LobbyState) {
    request(state, false);
}

fn request(state: &mut LobbyState, retry: bool) {
    if !state.central_ready()
        || state.central_terms_pending()
        || !state.has_central_account()
        || state.settings.is_open()
    {
        return;
    }
    #[cfg(feature = "dev-control")]
    if super::super::visual_fixture::fixture_session(state)
        && let Some(data) = super::super::visual_fixture::deck_rating(state)
    {
        if state.ranked_net.preview != Some(data) {
            state.ranked_net.preview = Some(data);
            state.ranked_net.changed();
        }
        return;
    }
    let Some(handle) = state.ranked_net.session.as_ref() else {
        return;
    };
    let format = super::super::queue::effective_format(state);
    let version = if let Some(deck) = state.ranked_net.registered() {
        Some(deck.version)
    } else if let Some((id, _)) = super::super::queue::selected(state) {
        handle.listed_deck_revision(id).ok().map(|r| (id, r))
    } else {
        None
    };
    let worker = &mut state.ranked_net;
    let Some((id, revision)) = version else {
        if worker.preview_jobs.target.is_some() {
            clear(worker);
        }
        return;
    };
    track(
        worker,
        format,
        deck::Source::at_revision(id, revision),
        retry,
    );
}

fn track(worker: &mut Worker, format: Format, source: deck::Source, retry: bool) {
    if worker.preview_jobs.target != Some((format, source)) {
        clear(worker);
    } else if !retry || worker.preview_busy {
        return;
    }
    worker.preview_error = None;
    worker.preview_jobs.target = Some((format, source));
    queue(worker, format, source);
    worker.changed();
}

fn queue(worker: &mut Worker, format: Format, source: deck::Source) {
    worker.preview_busy = true;
    worker.preview_jobs.wanted = Some((
        Instant::now() + Duration::from_millis(180),
        Query {
            generation: worker.preview_jobs.generation,
            format,
            source,
        },
    ));
}

/// Both private views rate the very same saved composition on Central's worker.
pub(super) async fn pool(
    source: deck::Source,
    account: &mut super::Clerk,
    format: Format,
) -> Result<Pool, Error> {
    let snapshot = source.read(account, format).await?;
    Ok(rating_pool(&snapshot.registration))
}

pub(super) fn poll(worker: &mut Worker, desk_open: bool) {
    if !desk_open && worker.preview_jobs.wanted.is_some() {
        clear(worker);
    }
    let Some(handle) = worker.session.as_ref() else {
        return;
    };
    if let Some(inbox) = &worker.preview_jobs.live {
        let Some((query, result)) = inbox.try_lock().ok().and_then(|mut slot| slot.take()) else {
            return;
        };
        worker.preview_jobs.live = None;
        if query.generation == worker.preview_jobs.generation {
            worker.preview_busy = false;
            let id = query.source.id();
            match result {
                Ok((revision, pool, value))
                    if value.format == query.format
                        && query.source.version() == (id, revision)
                        && (worker
                            .registered()
                            .is_some_and(|deck| deck.version == (id, revision))
                            || !handle.deck_cards_changed(id, revision)) =>
                {
                    let cards = RatedCards::of(query.format, &pool);
                    handle.learn_deck_cards(id, revision, cards);
                    worker.room_ratings.remember(&pool, value, Instant::now());
                    show(worker, query.source, value);
                }
                Ok(_) => worker.preview_error = Some(Error::Conflict),
                Err(error) => worker.preview_error = Some(error),
            }
            worker.changed();
        }
        return;
    }
    let Some((at, query)) = worker.preview_jobs.wanted else {
        return;
    };
    if at > Instant::now() {
        return;
    }
    worker.preview_jobs.wanted = None;
    let registered = worker
        .registered()
        .filter(|f| f.version == query.source.version() && f.deck.format == query.format)
        .map(|f| f.rating_pool.clone());
    let inbox: Inbox = Arc::default();
    let writer = inbox.clone();
    let accepted = handle.submit(async move |account| {
        let pool = if let Some(pool) = registered {
            Ok(pool)
        } else {
            pool(query.source, account, query.format).await
        };
        let result = match pool {
            Ok(pool) => account
                .preview_ranked_deck(query.format, pool.to_vec())
                .await
                .map(|value| (query.source.version().1, pool, value)),
            Err(error) => Err(error),
        };
        if let Ok(mut slot) = writer.lock() {
            *slot = Some((query, result));
        }
    });
    if accepted {
        worker.preview_jobs.live = Some(inbox);
    } else {
        worker.preview_error = Some(Error::Busy);
        worker.preview_busy = false;
        worker.changed();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_account::ranked::{League, PreviewSource, Rank};

    #[test]
    fn following_a_saved_revision_debounces_changes_and_never_retries_a_failed_request_in_a_loop() {
        let (session, _jobs) = central::Handle::queued_for_test();
        let mut worker = Worker::default();
        worker.session(Some(session));
        let format = Format::Standard;
        let id = Uuid::now_v7();
        let draft = deck::Source::at_revision(id, 4);
        track(&mut worker, format, draft, false);
        let (at, query) = worker.preview_jobs.wanted.unwrap();
        assert!(worker.preview_busy);
        track(&mut worker, format, draft, false);
        assert_eq!(worker.preview_jobs.wanted.unwrap().0, at);
        worker.preview_jobs.wanted = None;
        worker.preview_jobs.live =
            Some(Arc::new(Mutex::new(Some((query, Err(Error::Unavailable))))));
        poll(&mut worker, true);
        track(&mut worker, format, draft, false);
        assert_eq!(worker.preview_error, Some(Error::Unavailable));
        assert!(!worker.preview_busy && worker.preview_jobs.wanted.is_none());
        track(&mut worker, format, draft, true);
        assert!(worker.preview_busy && worker.preview_error.is_none());
        let newer = deck::Source::at_revision(id, 5);
        track(&mut worker, format, newer, false);
        let (_, newest) = worker.preview_jobs.wanted.unwrap();
        assert_ne!(query.generation, newest.generation);
        assert_eq!(newest.source.version(), (id, 5));
        poll(&mut worker, false);
        assert!(!worker.preview_busy && worker.preview_jobs.wanted.is_none());
    }

    #[test]
    fn clearing_a_preview_discards_the_result_from_a_superseded_deck_choice() {
        let (session, _jobs) = central::Handle::queued_for_test();
        let mut worker = Worker::default();
        worker.session(Some(session));
        let format = Format::Commander;
        let query = Query {
            generation: worker.preview_jobs.generation,
            format,
            source: deck::Source::at_revision(Uuid::now_v7(), 1),
        };
        let unseen = DeckPreview {
            format,
            source: PreviewSource::New,
            elo: 1000,
            edit_loss: 0,
            rank: Rank {
                league: League::Paper,
                division: Some(4),
                champion_place: None,
            },
            placement_games: 0,
            changed_copies: 0,
            compared_copies: 0,
        };
        worker.preview_busy = true;
        worker.preview_jobs.live = Some(Arc::new(Mutex::new(Some((
            query,
            Ok((1, Arc::from([]), unseen)),
        )))));
        clear(&mut worker);
        poll(&mut worker, true);
        assert!(worker.preview.is_none());
        assert!(worker.preview_error.is_none());
        assert!(!worker.preview_busy);
    }
}
