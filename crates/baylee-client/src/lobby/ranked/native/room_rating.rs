//! Private, revision-bound ratings shared by the library, pickers and room.
//! Browsing can reuse a confirmed Ranked preview. Only an explicit press can
//! send this deck's rating pool to Central from the room.
use super::{Format, LobbyState, RankedSocket, central, deck::Source, preview};
use crate::lobby::http::submitted::worn::{Binding, confirmed_deck};
use baylee_account::ranked::{DeckPreview, PreviewSource};
use baylee_client_core::{i18n::Phrase, lobby::Screen};
use bevy::prelude::*;
use std::{
    collections::VecDeque,
    sync::{Arc, Mutex, Weak, mpsc},
    time::{Duration, Instant},
};

const CAPACITY: usize = 32;
const LIFETIME: Duration = Duration::from_mins(15);
const DEBOUNCE: Duration = Duration::from_millis(180);
const TIMEOUT: Duration = Duration::from_secs(30);

/// Read only a recorded rating of this account's current library revision.
/// A frozen queue entry uses its own preview, even if its shelf copy changed.
pub(in crate::lobby) fn recorded_deck(
    state: &LobbyState,
    deck: &baylee_client_core::lobby::DeckSummary,
) -> Option<DeckPreview> {
    let cache = &state.ranked_net.room_ratings;
    if cache.saved.is_empty() || !state.has_central_account() || state.central_terms_pending() {
        return None;
    }
    let account = state.central.as_ref()?.handle.as_ref()?;
    if !account.is_active() || !state.ranked_net.belongs_to(account) {
        return None;
    }
    let id = uuid::Uuid::parse_str(&deck.id).ok()?;
    let source = Source::at_revision(id, account.listed_deck_revision(id).ok()?);
    let sample = cache.recorded(source, deck.format.parse().ok()?, Instant::now())?;
    Some(sample.value)
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Sample {
    source: Source,
    value: DeckPreview,
    until: Instant,
}

/// A change of seat, account, gateway or accepted submission replaces this
/// binding, even when the new deck has the same name and format.
struct Selection<'a> {
    binding: &'a Arc<Binding>,
    account: &'a central::Handle,
    game: &'a str,
    seat: u32,
    name: &'a str,
    source: Source,
    format: Format,
}

fn selection(state: &LobbyState) -> Option<Selection<'_>> {
    if !state.has_central_account()
        || state.central_terms_pending()
        || state.replays.watching.is_some()
        || state.replays.next.is_some()
    {
        return None;
    }
    let (id, revision) = confirmed_deck(state)?;
    let account = state.central.as_ref()?.handle.as_ref()?;
    if !account.is_active()
        || !state.ranked_net.belongs_to(account)
        || account.deck_revision_changed(id, revision)
    {
        return None;
    }
    let ticket = state.lobby.table()?;
    let mut buffer = [0; 36];
    let key: &str = id.hyphenated().encode_lower(&mut buffer);
    let mut matches = state.lobby.decks().iter().filter(|d| d.id == key);
    let deck = matches.next()?;
    if matches.next().is_some() || deck.name.is_empty() {
        return None;
    }
    if let Some(game) = state
        .lobby
        .games()
        .iter()
        .find(|g| g.id == ticket.game_id && !g.seats.is_empty())
    {
        let chair = game.mine()?;
        if chair.guest || chair.deck != deck.name || chair.format != deck.format {
            return None;
        }
    }
    Some(Selection {
        binding: state.casual_worn.as_ref()?,
        account,
        game: &ticket.game_id,
        seat: ticket.seat,
        name: &deck.name,
        source: Source::at_revision(id, revision),
        format: deck.format.parse().ok()?,
    })
}

fn in_room(state: &LobbyState) -> bool {
    state.lobby.awaiting().is_some()
        && matches!(state.lobby.screen(), Screen::Table)
        && !state.settings_open()
        && !state.terms.up()
}

#[derive(Default)]
pub(super) struct Session {
    saved: VecDeque<Sample>,
    sweep: Option<Instant>,
    request: Option<Request>,
}

impl Session {
    pub(super) fn remember(&mut self, source: Source, value: DeckPreview, now: Instant) {
        self.saved
            .retain(|s| s.until > now && s.source.id() != source.id());
        if value.source == PreviewSource::Recorded {
            self.saved.push_front(Sample {
                source,
                value,
                until: now + LIFETIME,
            });
            self.saved.truncate(CAPACITY);
        }
    }

    fn prune(&mut self, account: Option<&central::Handle>, now: Instant) -> bool {
        if self.saved.is_empty() || self.sweep.is_some_and(|at| now < at) {
            return false;
        }
        let before = self.saved.len();
        self.saved.retain(|sample| {
            let (id, revision) = sample.source.version();
            sample.until > now && account.is_some_and(|h| !h.deck_revision_changed(id, revision))
        });
        self.sweep = Some(now + Duration::from_secs(5));
        self.saved.len() != before
    }

    fn recorded(&self, source: Source, format: Format, now: Instant) -> Option<Sample> {
        self.saved
            .iter()
            .copied()
            .find(|s| s.source == source && s.value.format == format && s.until > now)
    }

    fn sample(&self, selected: &Selection, now: Instant) -> Option<Sample> {
        // A projected initial Elo belongs only to the requesting seat.
        if let Some(request) = self.request.as_ref().filter(|r| r.matches(selected))
            && let Step::Estimate(s) = &request.step
            && s.until > now
        {
            return Some(*s);
        }
        self.recorded(selected.source, selected.format, now)
    }

    fn advance(&mut self, selected: Option<&Selection>, now: Instant, waiting: bool) -> bool {
        let Some(request) = self.request.as_mut() else {
            return false;
        };
        let Some(seat) = selected.filter(|s| request.matches(s)) else {
            self.request = None;
            return true;
        };
        let result = match &mut request.step {
            Step::Delayed(_) if !waiting => {
                self.request = None;
                return true;
            }
            Step::Delayed(at) if *at <= now => {
                request.step = start(seat, now);
                return matches!(request.step, Step::Failed);
            }
            Step::Reading { receive, until, .. } if now < *until => {
                match receive
                    .get_mut()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .try_recv()
                {
                    Ok(value) => value,
                    Err(mpsc::TryRecvError::Empty) => return false,
                    Err(mpsc::TryRecvError::Disconnected) => None,
                }
            }
            Step::Reading { .. } => None,
            Step::Estimate(s) if s.until <= now => {
                self.request = None;
                return true;
            }
            _ => return false,
        };
        let Some(value) = result.filter(|value| value.format == seat.format) else {
            request.step = Step::Failed;
            return true;
        };
        if value.source == PreviewSource::Recorded {
            self.request = None;
        } else {
            request.step = Step::Estimate(Sample {
                source: seat.source,
                value,
                until: now + LIFETIME,
            });
        }
        self.remember(seat.source, value, now);
        true
    }
}

struct Request {
    binding: Weak<Binding>,
    source: Source,
    format: Format,
    step: Step,
}

impl Request {
    fn matches(&self, seat: &Selection) -> bool {
        self.binding.as_ptr() == Arc::as_ptr(seat.binding)
            && self.source == seat.source
            && self.format == seat.format
    }
}

enum Step {
    Delayed(Instant),
    Reading {
        receive: Mutex<mpsc::Receiver<Option<DeckPreview>>>,
        _lifetime: Arc<()>,
        until: Instant,
    },
    Failed,
    Estimate(Sample),
}

fn start(seat: &Selection, now: Instant) -> Step {
    let (send, receive) = mpsc::sync_channel(1);
    let lifetime = Arc::new(());
    let live = Arc::downgrade(&lifetime);
    let handle = seat.account.clone();
    let source = seat.source;
    let format = seat.format;
    let (id, revision) = source.version();
    let until = now + TIMEOUT;
    if !seat.account.submit(move |account| {
        let current = || {
            live.strong_count() > 0
                && Instant::now() < until
                && handle.is_active()
                && handle.listed_deck_revision(id) == Ok(revision)
        };
        if !current() {
            return;
        }
        let Ok(pool) = preview::pool(source, account, format) else {
            return;
        };
        if current() {
            let _ = send.try_send(account.preview_ranked_deck(format, pool).ok());
        }
    }) {
        return Step::Failed;
    }
    Step::Reading {
        receive: Mutex::new(receive),
        _lifetime: lifetime,
        until,
    }
}

pub(crate) fn room_rating_status(state: &LobbyState) -> Option<Phrase> {
    if !in_room(state) {
        return None;
    }
    let selected = selection(state)?;
    let cache = &state.ranked_net.room_ratings;
    if let Some(request) = cache.request.as_ref().filter(|r| r.matches(&selected)) {
        match request.step {
            Step::Delayed(_) | Step::Reading { .. } => return Some(Phrase::RankedBoardLoading),
            Step::Failed => return Some(Phrase::RankedPreviewFailed),
            Step::Estimate(_) => {}
        }
    }
    Some(if cache.sample(&selected, Instant::now()).is_some() {
        Phrase::RankedPreviewRefresh
    } else {
        Phrase::RankedPreview
    })
}

pub(crate) fn request_room_rating(state: &mut LobbyState) {
    if !in_room(state) {
        return;
    }
    let Some(seat) = selection(state) else { return };
    if state.room_deck_seat != Some(seat.seat)
        || state
            .ranked_net
            .room_ratings
            .request
            .as_ref()
            .is_some_and(|r| {
                r.matches(&seat) && matches!(r.step, Step::Delayed(_) | Step::Reading { .. })
            })
    {
        return;
    }
    state.ranked_net.room_ratings.request = Some(Request {
        binding: Arc::downgrade(seat.binding),
        source: seat.source,
        format: seat.format,
        step: Step::Delayed(Instant::now() + DEBOUNCE),
    });
}

/// Only the projection for one's own confirmed seat reaches the renderers.
#[derive(Resource, Default)]
pub(crate) struct RoomRating(Option<Shown>);

struct Shown {
    binding: Weak<Binding>,
    game: String,
    seat: u32,
    name: String,
    sample: Sample,
}

impl RoomRating {
    pub(crate) fn for_game(&self, game: &str, seat: u32) -> Option<DeckPreview> {
        let shown = self.0.as_ref()?;
        (shown.game == game
            && shown.seat == seat
            && shown.sample.until > Instant::now()
            && shown.binding.strong_count() > 0)
            .then_some(shown.sample.value)
    }

    pub(crate) fn for_seat(
        &self,
        game: &str,
        seat: u32,
        name: &str,
        format: &str,
    ) -> Option<DeckPreview> {
        let preview = self.for_game(game, seat)?;
        (self.0.as_ref()?.name == name && preview.format.as_str() == format).then_some(preview)
    }
}

fn refresh(
    mut state: ResMut<LobbyState>,
    mut rating: ResMut<RoomRating>,
    duel: Option<Res<crate::Duel>>,
    ranked: Option<Res<RankedSocket>>,
) {
    let current = &state.ranked_net.room_ratings;
    if current.saved.is_empty() && current.request.is_none() && rating.0.is_none() {
        return;
    }
    let now = Instant::now();
    let mut cache = std::mem::take(&mut state.bypass_change_detection().ranked_net.room_ratings);
    let pruned = cache.prune(state.ranked_net.session.as_ref(), now);
    let selected = if ranked.is_some() || duel.is_some_and(|d| d.watching || d.replay.is_some()) {
        None
    } else {
        selection(&state)
    };
    let redraw = cache.advance(selected.as_ref(), now, in_room(&state));
    let active = selected.and_then(|s| Some((cache.sample(&s, now)?, s)));
    let changed = match (&rating.0, &active) {
        (Some(old), Some((sample, seat))) => {
            old.sample != *sample || old.binding.as_ptr() != Arc::as_ptr(seat.binding)
        }
        (None, None) => false,
        _ => true,
    };
    if changed {
        rating.0 = active.map(|(sample, seat)| Shown {
            binding: Arc::downgrade(seat.binding),
            game: seat.game.into(),
            seat: seat.seat,
            name: seat.name.into(),
            sample,
        });
    }
    state.bypass_change_detection().ranked_net.room_ratings = cache;
    if pruned || redraw || changed {
        state.set_changed();
    }
}

pub(crate) fn install_room_rating(app: &mut App) {
    app.init_resource::<RoomRating>()
        .add_systems(Update, refresh.after(super::poll).before(crate::lobby::ui));
}

#[cfg(test)]
mod tests;
