//! Private ratings shared by the library, pickers and room, kept for the
//! account's session by format and card pool. Browsing can reuse a confirmed
//! Ranked preview and never sends a deck of its own accord: only the Ranked
//! desk and an explicit press in the room do. A rating that has grown old is
//! asked again in the background with the pool that was sent for it.
use super::{Format, LobbyState, RankedSocket, central, deck::Source, preview};
use crate::DuelPhase;
use crate::lobby::{
    central::decks::rated::RatedCards,
    http::submitted::worn::{Binding, confirmed_deck},
};
use baylee_account::ranked::{DeckPreview, PoolEntry, PreviewSource};
use baylee_client_core::{i18n::Phrase, lobby::Screen};
use bevy::prelude::*;
use std::{
    collections::VecDeque,
    sync::{Arc, Mutex, Weak, mpsc},
    time::Duration,
};
use web_time::Instant;

const CAPACITY: usize = 128;
/// When a confirmed rating is asked again. It stays in use meanwhile.
const FRESH: Duration = Duration::from_mins(15);
/// The wait after a background read that brought no answer.
const RETRY: Duration = Duration::from_mins(5);
/// An estimate is not a rating, and belongs to one seat for this long.
const ESTIMATE: Duration = Duration::from_mins(15);
const SWEEP: Duration = Duration::from_secs(5);
const DEBOUNCE: Duration = Duration::from_millis(180);
const TIMEOUT: Duration = Duration::from_secs(30);

type Pool = Arc<[PoolEntry]>;

/// Read only a recorded rating of the cards this account's library lists.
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
    let cards = account.deck_cards(id, account.listed_deck_revision(id).ok()?)?;
    cache.recorded(cards, deck.format.parse().ok()?)
}

/// A rating Central confirmed for one format and card pool of this account.
struct Rated {
    cards: RatedCards,
    pool: Pool,
    value: DeckPreview,
    due: Instant,
}

/// What a seat shows: a confirmed rating, or an estimate with its end.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Sample {
    value: DeckPreview,
    until: Option<Instant>,
}

impl Sample {
    fn stands(self, now: Instant) -> bool {
        self.until.is_none_or(|until| until > now)
    }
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
        || account.deck_cards_changed(id, revision)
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
    saved: VecDeque<Rated>,
    sweep: Option<Instant>,
    request: Option<Request>,
    renewal: Option<Renewal>,
}

/// One background read of a rating this session already had.
struct Renewal {
    cards: RatedCards,
    pool: Pool,
    receive: Mutex<mpsc::Receiver<Option<DeckPreview>>>,
    _lifetime: Arc<()>,
    until: Instant,
}

impl Session {
    /// Central's answer for this pool. Only a recorded rating is kept, and
    /// any other answer ends the one held before it.
    pub(super) fn remember(&mut self, pool: &Pool, value: DeckPreview, now: Instant) {
        let cards = RatedCards::of(value.format, pool);
        self.saved.retain(|rated| rated.cards != cards);
        if value.source == PreviewSource::Recorded {
            self.saved.push_front(Rated {
                cards,
                pool: pool.clone(),
                value,
                due: now + FRESH,
            });
            self.saved.truncate(CAPACITY);
        }
    }

    /// A match was rated. With the played pool known, only its rating is
    /// replaced, since Central rates every composition on its own. Without
    /// it (a match of another device), every rating of the format is asked
    /// again. A read that set out before the result is not used.
    pub(super) fn settled(
        &mut self,
        format: Format,
        played: Option<(&Pool, DeckPreview)>,
        now: Instant,
    ) {
        let cards = played.map(|(pool, _)| RatedCards::of(format, pool));
        if self
            .renewal
            .as_ref()
            .is_some_and(|r| cards.is_none_or(|cards| cards == r.cards))
        {
            self.renewal = None;
        }
        if self.request.as_ref().is_some_and(|r| r.format == format) {
            self.request = None;
        }
        if let Some((pool, value)) = played {
            self.remember(pool, value, now);
            return;
        }
        for rated in &mut self.saved {
            if rated.value.format == format {
                rated.due = now;
            }
        }
    }

    fn recorded(&self, cards: RatedCards, format: Format) -> Option<DeckPreview> {
        self.saved
            .iter()
            .find(|rated| rated.cards == cards && rated.value.format == format)
            .map(|rated| rated.value)
    }

    fn sample(&self, selected: &Selection, now: Instant) -> Option<Sample> {
        // A projected initial Elo belongs only to the requesting seat.
        if let Some(request) = self.request.as_ref().filter(|r| r.matches(selected))
            && let Step::Estimate(sample) = request.step
            && sample.stands(now)
        {
            return Some(sample);
        }
        let (id, revision) = selected.source.version();
        let cards = selected.account.deck_cards(id, revision)?;
        Some(Sample {
            value: self.recorded(cards, selected.format)?,
            until: None,
        })
    }

    /// Takes the answer of the read in flight, and starts the next one that
    /// is due for a deck `listed` still names. Whether a shown value changed.
    fn renew(
        &mut self,
        account: &central::Handle,
        listed: impl Fn(RatedCards) -> bool,
        now: Instant,
    ) -> bool {
        if let Some(renewal) = &mut self.renewal {
            let answer = renewal
                .receive
                .get_mut()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .try_recv();
            let value = match answer {
                Err(mpsc::TryRecvError::Empty) if now < renewal.until => return false,
                Err(_) => None,
                Ok(value) => value,
            };
            let (cards, pool) = (renewal.cards, renewal.pool.clone());
            self.renewal = None;
            let Some(rated) = self.saved.iter_mut().find(|rated| rated.cards == cards) else {
                return false;
            };
            let Some(value) = value.filter(|value| value.format == rated.value.format) else {
                rated.due = now + RETRY;
                return false;
            };
            let changed = rated.value != value;
            if changed {
                self.remember(&pool, value, now);
            } else {
                rated.due = now + FRESH;
            }
            return changed;
        }
        if self.sweep.is_some_and(|at| now < at) {
            return false;
        }
        self.sweep = Some(now + SWEEP);
        let Some(rated) = self
            .saved
            .iter()
            .find(|rated| rated.due <= now && listed(rated.cards))
        else {
            return false;
        };
        let (send, receive) = mpsc::sync_channel(1);
        let lifetime = Arc::new(());
        let live = Arc::downgrade(&lifetime);
        let (format, pool) = (rated.value.format, rated.pool.clone());
        let until = now + TIMEOUT;
        if account.submit(async move |account| {
            if live.strong_count() > 0 {
                let value = account.preview_ranked_deck(format, pool.to_vec()).await;
                let _ = send.try_send(value.ok());
            }
        }) {
            self.renewal = Some(Renewal {
                cards: rated.cards,
                pool: rated.pool.clone(),
                receive: Mutex::new(receive),
                _lifetime: lifetime,
                until,
            });
        }
        false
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
            Step::Estimate(sample) if !sample.stands(now) => {
                self.request = None;
                return true;
            }
            _ => return false,
        };
        let Some((pool, value)) = result.filter(|(_, value)| value.format == seat.format) else {
            request.step = Step::Failed;
            return true;
        };
        if value.source == PreviewSource::Recorded {
            self.request = None;
        } else {
            request.step = Step::Estimate(Sample {
                value,
                until: Some(now + ESTIMATE),
            });
        }
        self.remember(&pool, value, now);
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
        receive: Mutex<mpsc::Receiver<Option<(Pool, DeckPreview)>>>,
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
    if !seat.account.submit(async move |account| {
        let current = || {
            live.strong_count() > 0
                && Instant::now() < until
                && handle.is_active()
                && !handle.deck_cards_changed(id, revision)
        };
        if !current() {
            return;
        }
        let Ok(pool) = preview::pool(source, account, format).await else {
            return;
        };
        handle.learn_deck_cards(id, revision, RatedCards::of(format, &pool));
        if current() {
            let value = account
                .preview_ranked_deck(format, pool.to_vec())
                .await
                .ok();
            let _ = send.try_send(value.map(|value| (pool, value)));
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
            && shown.sample.stands(Instant::now())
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

/// Ratings are asked again only in the lobby, for a deck still on the shelf.
fn renew(state: &LobbyState, cache: &mut Session, in_lobby: bool, now: Instant) -> bool {
    let Some(account) = state.ranked_net.session.as_ref().filter(|account| {
        in_lobby
            && account.is_active()
            && state.has_central_account()
            && !state.central_terms_pending()
    }) else {
        return false;
    };
    let listed = |cards| {
        state.lobby.decks().iter().any(|deck| {
            uuid::Uuid::parse_str(&deck.id).is_ok_and(|id| {
                account
                    .listed_deck_revision(id)
                    .is_ok_and(|revision| account.deck_cards(id, revision) == Some(cards))
            })
        })
    };
    cache.renew(account, listed, now)
}

fn refresh(
    mut state: ResMut<LobbyState>,
    mut rating: ResMut<RoomRating>,
    duel: Option<Res<crate::Duel>>,
    ranked: Option<Res<RankedSocket>>,
    phase: Option<Res<State<DuelPhase>>>,
) {
    let current = &state.ranked_net.room_ratings;
    if current.saved.is_empty() && current.request.is_none() && rating.0.is_none() {
        return;
    }
    let now = Instant::now();
    let mut cache = std::mem::take(&mut state.bypass_change_detection().ranked_net.room_ratings);
    let renewed = renew(
        &state,
        &mut cache,
        ranked.is_none() && phase.is_none_or(|p| *p.get() == DuelPhase::Closed),
        now,
    );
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
    if renewed || redraw || changed {
        state.set_changed();
    }
}

pub(crate) fn install_room_rating(app: &mut App) {
    app.init_resource::<RoomRating>()
        .add_systems(Update, refresh.after(super::poll).before(crate::lobby::ui));
}

/// One pool per deck, for a fixture or test whose decks hold no cards.
#[cfg(any(test, feature = "dev-control"))]
pub(super) fn stand_in_pool(id: uuid::Uuid) -> Pool {
    let mut card = [0; 32];
    card[..16].copy_from_slice(id.as_bytes());
    [PoolEntry { card, copies: 60 }].into()
}

#[cfg(test)]
mod tests;
