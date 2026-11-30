use super::{Award, Lang, Phrase, RankArt, Seat};
use crate::lobby::{
    LobbyState,
    central::Handle,
    ranked::{format_name, league_name, native::RankedSocket, rank_name},
    ranked_profile::Book,
};
use baylee_account::ranked::{DeckPreview, Format, Id, PreviewSource, Rank, Standing};
use baylee_client_core::{aiplayers::AiBadge, lobby::GameSeat};
use bevy::prelude::*;
use std::sync::{Arc, Mutex};

pub(super) type Sources<'w, 's> = (
    Option<Res<'w, RankedSocket>>,
    Option<Res<'w, Book>>,
    Local<'s, DeckRead>,
);

struct DeckPreviewReply(Option<DeckPreview>);

/// One optional Central read for the exact local deck. It can arrive under the
/// curtain or after it and never participates in readiness.
#[derive(Default)]
pub(in crate::arrival) struct DeckRead {
    bound: Option<(Id, Handle)>,
    pending: Option<Arc<Mutex<Option<DeckPreviewReply>>>>,
    rating: Option<DeckPreview>,
    tried: bool,
    retry_at: f64,
}

impl DeckRead {
    pub(super) fn poll(
        &mut self,
        socket: Option<&RankedSocket>,
        lobby: Option<&LobbyState>,
        now: f64,
    ) {
        let Some((socket, deck, owner)) = socket
            .and_then(|socket| Some((socket, socket.arrival_deck.as_ref()?)))
            .zip(
                lobby
                    .and_then(LobbyState::central_handle)
                    .filter(Handle::is_active),
            )
            .map(|((socket, deck), owner)| (socket, deck, owner))
        else {
            *self = Self::default();
            return;
        };
        if self
            .bound
            .as_ref()
            .is_none_or(|(id, previous)| *id != socket.match_id || !owner.same_session(previous))
        {
            *self = Self {
                bound: Some((socket.match_id, owner.clone())),
                ..Default::default()
            };
        }
        if let Some(rating) = deck.rating {
            self.rating = Some(rating);
            return;
        }
        if let Some(pending) = &self.pending
            && let Some(DeckPreviewReply(rating)) =
                pending.try_lock().ok().and_then(|mut slot| slot.take())
        {
            self.rating = rating;
            self.pending = None;
        }
        if self.tried || now < self.retry_at {
            return;
        }
        let format = socket.format;
        let pool = deck.pool.clone();
        let pending: Arc<Mutex<Option<DeckPreviewReply>>> = Arc::default();
        let inbox = pending.clone();
        if owner.submit(move |account| {
            let result = account
                .preview_ranked_deck(format, pool.to_vec())
                .ok()
                .filter(|preview| preview.format == format);
            if let Ok(mut slot) = inbox.lock() {
                *slot = Some(DeckPreviewReply(result));
            }
        }) {
            self.pending = Some(pending);
            self.tried = true;
        } else {
            self.retry_at = now + 0.5;
        }
    }

    pub(super) fn value(&self) -> Option<DeckPreview> {
        self.rating
    }
}

pub(super) struct Details<'a> {
    pub(super) socket: Option<&'a RankedSocket>,
    pub(super) book: Option<&'a Book>,
    pub(super) deck: Option<DeckPreview>,
    pub(super) lobby: Option<&'a LobbyState>,
}

impl Details<'_> {
    pub(super) fn waiting_seats(&self, lang: Lang) -> Vec<Seat> {
        let Some(socket) = self.socket else {
            return Vec::new();
        };
        (0..2)
            .map(|index| {
                let mut seat = super::seat("", socket.seat == index, false, None, None, lang);
                self.seat(&mut seat, None, None, lang);
                seat
            })
            .collect()
    }

    pub(super) fn seat(
        &self,
        seat: &mut Seat,
        listed: Option<&GameSeat>,
        ai: Option<&AiBadge>,
        lang: Lang,
    ) {
        let rank_format = self.socket.map(|s| s.format);
        let format =
            rank_format.or_else(|| listed.and_then(|chair| chair.format.parse::<Format>().ok()));
        if seat.own && self.socket.is_some() {
            if let Some(handle) = self
                .lobby
                .and_then(|lobby| lobby.central.as_ref())
                .and_then(|central| central.profile_handle.as_ref())
            {
                seat.handle.clone_from(handle);
            }
        } else if !seat.own {
            let known = self
                .socket
                .zip(self.lobby)
                .and_then(|(socket, lobby)| lobby.ranked_net.opponent_in(socket.match_id));
            if let Some(handle) = known.and_then(|opponent| opponent.name.as_ref()) {
                seat.handle.clone_from(handle);
            }
            if let Some(ai) = ai
                .or_else(|| known.and_then(|opponent| opponent.ai.as_ref()))
                .or_else(|| self.socket.and_then(|socket| socket.opponent_ai.as_ref()))
            {
                seat.ai = Some(ai.kind);
                seat.role = baylee_client_core::aiplayers::label(ai, lang);
            }
        }
        let standing = self.book.and_then(|book| {
            if let Some(format) = rank_format.filter(|_| seat.own) {
                book.own_player(format)
            } else {
                book.arrival_player(&seat.handle, format)
            }
        });
        seat.player = standing.map_or_else(
            || Award {
                frame: RankArt::frame("unranked", None, None),
                ..Default::default()
            },
            |standing| player_award(standing, rank_format.is_none(), lang),
        );
        if let Some(socket) = self.socket {
            if seat.own {
                if let Some(deck) = &socket.arrival_deck {
                    if !deck.name.is_empty() {
                        seat.deck.clone_from(&deck.name);
                    }
                    seat.deck_award = self
                        .deck
                        .map_or_else(Award::default, |value| deck_award(value, lang));
                }
            } else {
                seat.deck = Phrase::ArrivalPrivateDeck.text(lang).into();
            }
            if seat.deck_award.label.is_empty() {
                seat.deck_award.label = format_name(socket.format, lang).into();
            }
        } else if let Some(format) = format {
            seat.deck_award.label = format_name(format, lang).into();
        }
    }
}

fn player_award(standing: &Standing, show_format: bool, lang: Lang) -> Award {
    let rank = standing.rank;
    let mut label = standing_label(rank, standing.elo, lang);
    if show_format {
        label = format!("{} · {label}", format_name(standing.format, lang));
    }
    Award {
        label,
        badge: badge(rank, false),
        frame: RankArt::frame(
            league_name(rank.league, Lang::En),
            rank.division,
            rank.champion_place.map(u32::from),
        ),
    }
}

fn deck_award(preview: DeckPreview, lang: Lang) -> Award {
    let standing = standing_label(preview.rank, preview.elo, lang);
    let label = if preview.source == PreviewSource::Recorded {
        format!("{} · {standing}", format_name(preview.format, lang))
    } else {
        format!("{standing} · {}", Phrase::ArrivalDeckRating.text(lang))
    };
    Award {
        label,
        badge: badge(preview.rank, true),
        frame: None,
    }
}

fn standing_label(rank: Rank, elo: i32, lang: Lang) -> String {
    Phrase::ArrivalStanding.fill(lang, &[&rank_name(rank, lang), &elo.to_string()])
}

fn badge(rank: Rank, deck: bool) -> Option<RankArt> {
    RankArt::badge(
        league_name(rank.league, Lang::En),
        rank.division,
        deck,
        rank.champion_place.map(u32::from),
    )
}
