use super::{Honour, Lang, Phrase, RankArt, Seat};
use crate::feltmat::ranked_tier_index;
use crate::lobby::{
    LobbyState,
    central::Handle,
    ranked::{format_name, league_name, native::RankedSocket, rank_name},
    ranked_profile::{Book, Profile},
};
use baylee_account::ranked::{
    AwardKind, DeckPreview, Format, Id, League, PreviewSource, Rank, Record, Standing, Track,
};
use baylee_client_core::{aiplayers::AiBadge, lobby::GameSeat};
use bevy::prelude::*;
use std::sync::{Arc, Mutex};

pub(super) type Sources<'w, 's> = (
    Option<Res<'w, RankedSocket>>,
    Option<Res<'w, Book>>,
    Local<'s, DeckRead>,
);

struct DeckPreviewReply(Option<DeckPreview>);

/// One optional Central read for the exact local deck. When the Ranked desk
/// preview is preserved across queue join (`ArrivalDeck.rating`), this settles
/// immediately with zero network round-trip; otherwise it falls back cleanly
/// and mutates the reserved deck slot in place without rebuilding the DOM.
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
        seat.is_ranked = self.socket.is_some();
        if let Some(fmt) = format {
            seat.format_label = format_name(fmt, lang).into();
        }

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
                seat.identity_badge = baylee_client_core::aiplayers::label(ai, lang);
            }
        }

        let profile: Option<&Profile> = self.book.and_then(|book| {
            if seat.own && rank_format.is_some() {
                book.own_profile_ref()
                    .or_else(|| book.arrival_profile(&seat.handle))
            } else {
                book.arrival_profile(&seat.handle)
            }
        });
        let standing = self.book.and_then(|book| {
            if let Some(format) = rank_format.filter(|_| seat.own) {
                book.own_player(format)
            } else {
                book.arrival_player(&seat.handle, format)
            }
        });

        apply_player_standing(seat, standing, rank_format.is_none(), lang);
        apply_player_awards(seat, profile, self.book, lang);
        apply_deck_section(seat, self.socket, self.deck, profile, format, lang);
    }
}

fn apply_player_standing(
    seat: &mut Seat,
    standing: Option<&Standing>,
    show_format: bool,
    lang: Lang,
) {
    let Some(s) = standing else {
        seat.player_frame = RankArt::frame("unranked", None, None);
        if seat.is_ranked {
            seat.player_rank = Phrase::RankedUnranked.text(lang).into();
            seat.tier_index = Some(11);
        }
        return;
    };
    let rank = s.rank;
    seat.tier_index = Some(ranked_tier_index(rank.league));
    seat.player_badge = badge(rank, false);
    seat.player_frame = RankArt::frame(
        league_name(rank.league, Lang::En),
        rank.division,
        rank.champion_place.map(u32::from),
    );
    if rank.league == League::Unranked {
        seat.player_rank = if s.placement_games > 0 {
            Phrase::RankedPlacements.fill(lang, &[&s.placement_games.to_string()])
        } else {
            Phrase::RankedUnranked.text(lang).into()
        };
        seat.player_elo.clear();
    } else {
        let name = rank_name(rank, lang);
        seat.player_rank = if show_format {
            format!("{} · {name}", format_name(s.format, lang))
        } else {
            name
        };
        seat.player_elo = Phrase::RankedElo.fill(lang, &[&s.elo.to_string()]);
    }
    let season = Record {
        games: s.games,
        wins: s.wins,
        losses: s.losses,
        draws: s.draws,
    };
    seat.season_record = format_record(Phrase::ProfileSeason, season, lang);
    seat.career_record = format_record(Phrase::ProfileCareer, s.career, lang);
}

fn apply_player_awards(
    seat: &mut Seat,
    profile: Option<&Profile>,
    book: Option<&Book>,
    lang: Lang,
) {
    seat.player_awards.clear();
    if let Some(p) = profile {
        let mut honours: Vec<_> = p
            .awards
            .iter()
            .filter(|a| a.track == Track::Player)
            .collect();
        honours.sort_by_key(|a| {
            (
                std::cmp::Reverse(a.rank.league),
                a.rank.division,
                a.rank.champion_place,
                a.kind != AwardKind::SeasonFinish,
                a.format,
            )
        });
        for award in honours {
            if seat.player_awards.len() >= 3 {
                break;
            }
            let kind_text = match award.kind {
                AwardKind::Peak => Phrase::ProfilePeak.text(lang),
                AwardKind::SeasonFinish => Phrase::ProfileSeasonFinish.text(lang),
            };
            let label = format!("{} · {kind_text}", rank_name(award.rank, lang));
            if seat.player_awards.iter().any(|h| h.label == label) {
                continue;
            }
            seat.player_awards.push(Honour {
                label,
                badge: badge(award.rank, false),
                gold: award.kind == AwardKind::SeasonFinish || award.rank.league >= League::Gold,
            });
        }
    }
    if seat.own
        && seat.player_awards.len() < 3
        && let Some(book) = book
    {
        for (title, material) in book.own_top_medals(3 - seat.player_awards.len()) {
            seat.player_awards.push(Honour {
                label: format!("{} · {}", title.text(lang), material.text(lang)),
                badge: None,
                gold: true,
            });
        }
    }
}

fn apply_deck_section(
    seat: &mut Seat,
    socket: Option<&RankedSocket>,
    deck_preview: Option<DeckPreview>,
    profile: Option<&Profile>,
    format: Option<Format>,
    lang: Lang,
) {
    seat.deck_awards.clear();
    let best_deck = profile.and_then(|p| {
        p.formats
            .iter()
            .filter(|s| s.track == Track::Deck)
            .filter(|s| format.is_none_or(|f| s.format == f))
            .max_by_key(|s| (s.rank.league, s.elo))
    });

    if let Some(socket) = socket {
        if seat.own {
            if let Some(deck) = &socket.arrival_deck
                && !deck.name.is_empty()
            {
                seat.deck_name.clone_from(&deck.name);
            }
            seat.deck_private = false;
            if let Some(preview) = deck_preview {
                seat.deck_badge = badge(preview.rank, true);
                if preview.rank.league == League::Unranked {
                    seat.deck_rank = if preview.placement_games > 0 {
                        Phrase::RankedPlacements.fill(lang, &[&preview.placement_games.to_string()])
                    } else {
                        Phrase::RankedUnranked.text(lang).into()
                    };
                } else {
                    seat.deck_rank = standing_label(preview.rank, preview.elo, lang);
                }
                seat.deck_record = if preview.source == PreviewSource::Recorded {
                    best_deck
                        .map(|d| {
                            format_record(
                                Phrase::ProfileSeason,
                                Record {
                                    games: d.games,
                                    wins: d.wins,
                                    losses: d.losses,
                                    draws: d.draws,
                                },
                                lang,
                            )
                        })
                        .filter(|s| !s.is_empty())
                        .unwrap_or_else(|| format_name(preview.format, lang).into())
                } else {
                    Phrase::ArrivalDeckRating.text(lang).into()
                };
            } else if let Some(d) = best_deck {
                apply_deck_standing(seat, d, lang);
            } else {
                seat.deck_rank = format_name(socket.format, lang).into();
            }
        } else {
            seat.deck_name = Phrase::ArrivalPrivateDeck.text(lang).into();
            seat.deck_private = true;
            if let Some(d) = best_deck {
                apply_deck_standing(seat, d, lang);
            } else {
                seat.deck_rank = format_name(socket.format, lang).into();
            }
        }
    } else if let Some(d) = best_deck {
        apply_deck_standing(seat, d, lang);
    } else if let Some(format) = format {
        seat.deck_rank = format_name(format, lang).into();
    }

    if let Some(p) = profile {
        let mut deck_honours: Vec<_> = p.awards.iter().filter(|a| a.track == Track::Deck).collect();
        deck_honours.sort_by_key(|a| {
            (
                format.is_some_and(|f| a.format != f),
                std::cmp::Reverse(a.rank.league),
                a.rank.division,
                a.rank.champion_place,
                a.kind != AwardKind::SeasonFinish,
            )
        });
        for award in deck_honours {
            if seat.deck_awards.len() >= 2 {
                break;
            }
            let kind_text = match award.kind {
                AwardKind::Peak => Phrase::ProfilePeak.text(lang),
                AwardKind::SeasonFinish => Phrase::ProfileSeasonFinish.text(lang),
            };
            let label = format!("{} · {kind_text}", rank_name(award.rank, lang));
            if seat.deck_awards.iter().any(|h| h.label == label) {
                continue;
            }
            seat.deck_awards.push(Honour {
                label,
                badge: badge(award.rank, true),
                gold: award.kind == AwardKind::SeasonFinish || award.rank.league >= League::Gold,
            });
        }
    }
}

fn apply_deck_standing(seat: &mut Seat, d: &Standing, lang: Lang) {
    seat.deck_badge = badge(d.rank, true);
    seat.deck_rank = if d.rank.league == League::Unranked {
        if d.placement_games > 0 {
            Phrase::RankedPlacements.fill(lang, &[&d.placement_games.to_string()])
        } else {
            format_name(d.format, lang).into()
        }
    } else {
        standing_label(d.rank, d.elo, lang)
    };
    let season = Record {
        games: d.games,
        wins: d.wins,
        losses: d.losses,
        draws: d.draws,
    };
    seat.deck_record = format_record(Phrase::ProfileDeck, season, lang);
}

fn format_record(period: Phrase, r: Record, lang: Lang) -> String {
    if r.games == 0 {
        return String::new();
    }
    let rate = (100 * u64::from(r.wins) + u64::from(r.games) / 2) / u64::from(r.games);
    let wl = if r.draws > 0 {
        Phrase::RankedRecord.fill(
            lang,
            &[
                &r.wins.to_string(),
                &r.losses.to_string(),
                &r.draws.to_string(),
            ],
        )
    } else if lang == Lang::De {
        format!("{} S · {} N", r.wins, r.losses)
    } else {
        format!("{} W · {} L", r.wins, r.losses)
    };
    format!("{} · {wl} · {rate}%", period.text(lang))
}

fn standing_label(rank: Rank, elo: i32, lang: Lang) -> String {
    Phrase::ArrivalStanding.fill(lang, &[&rank_name(rank, lang), &elo.to_string()])
}

pub(super) fn badge(rank: Rank, deck: bool) -> Option<RankArt> {
    RankArt::badge(
        league_name(rank.league, Lang::En),
        rank.division,
        deck,
        rank.champion_place.map(u32::from),
    )
}

pub(super) fn warm_seat_art(seats: &[Seat], server: &AssetServer) {
    for seat in seats {
        if let Some(art) = seat.player_badge {
            let _ = art.warm(server);
        }
        if let Some(art) = seat.player_frame {
            let _ = art.warm(server);
        }
        if let Some(art) = seat.deck_badge {
            let _ = art.warm(server);
        }
        for honour in seat.player_awards.iter().chain(&seat.deck_awards) {
            if let Some(art) = honour.badge {
                let _ = art.warm(server);
            }
        }
    }
}

#[cfg(feature = "dev-control")]
#[allow(clippy::too_many_lines)]
pub(super) fn dev_preview_seats(mode: super::super::DevPreviewMode, lang: Lang) -> Vec<Seat> {
    use baylee_client_core::aiplayers::AiKind;
    let rank = |league, division, champion_place| Rank {
        league,
        division,
        champion_place,
    };
    let fmt = format_name(Format::Standard, lang).to_owned();
    let peak = Phrase::ProfilePeak.text(lang);
    let finish = Phrase::ProfileSeasonFinish.text(lang);

    let p1_rank = rank(League::Diamond, Some(2), None);
    let p1_deck_rank = rank(League::Platinum, Some(1), None);
    let p2_rank = rank(League::Master, None, None);
    let p2_deck_rank = rank(League::Diamond, Some(1), None);

    let p1 = Seat {
        handle: "Viktor#4201".into(),
        own: true,
        local_ai: false,
        ai: None,
        identity_badge: format!(
            "{} · {}",
            Phrase::You.text(lang),
            Phrase::ProfilePlayer.text(lang)
        ),
        is_ranked: matches!(mode, super::super::DevPreviewMode::Ranked1v1),
        format_label: fmt.clone(),
        tier_index: Some(ranked_tier_index(p1_rank.league)),
        player_rank: rank_name(p1_rank, lang),
        player_elo: Phrase::RankedElo.fill(lang, &["1942"]),
        season_record: format_record(
            Phrase::ProfileSeason,
            Record {
                games: 48,
                wins: 31,
                losses: 16,
                draws: 1,
            },
            lang,
        ),
        career_record: format_record(
            Phrase::ProfileCareer,
            Record {
                games: 312,
                wins: 189,
                losses: 120,
                draws: 3,
            },
            lang,
        ),
        player_awards: vec![
            Honour {
                label: format!(
                    "{} · {finish}",
                    rank_name(rank(League::Master, None, None), lang)
                ),
                badge: badge(rank(League::Master, None, None), false),
                gold: true,
            },
            Honour {
                label: format!(
                    "{} · {peak}",
                    rank_name(rank(League::Diamond, Some(1), None), lang)
                ),
                badge: badge(rank(League::Diamond, Some(1), None), false),
                gold: true,
            },
            Honour {
                label: format!(
                    "{} · {}",
                    Phrase::TowerSummit.text(lang),
                    Phrase::ChallengeGold.text(lang)
                ),
                badge: None,
                gold: true,
            },
        ],
        deck_name: "Azorius Tempo Control".into(),
        deck_private: false,
        deck_rank: standing_label(p1_deck_rank, 1875, lang),
        deck_record: format_record(
            Phrase::ProfileSeason,
            Record {
                games: 28,
                wins: 19,
                losses: 9,
                draws: 0,
            },
            lang,
        ),
        deck_awards: vec![
            Honour {
                label: format!("{} · {finish}", rank_name(p1_deck_rank, lang)),
                badge: badge(p1_deck_rank, true),
                gold: true,
            },
            Honour {
                label: format!(
                    "{} · {peak}",
                    rank_name(rank(League::Gold, Some(1), None), lang)
                ),
                badge: badge(rank(League::Gold, Some(1), None), true),
                gold: false,
            },
        ],
        player_badge: badge(p1_rank, false),
        player_frame: RankArt::frame(
            league_name(p1_rank.league, Lang::En),
            p1_rank.division,
            None,
        ),
        deck_badge: badge(p1_deck_rank, true),
    };

    let p2 = Seat {
        handle: "Klara#8819".into(),
        own: false,
        local_ai: false,
        ai: None,
        identity_badge: Phrase::ProfilePlayer.text(lang).into(),
        is_ranked: matches!(mode, super::super::DevPreviewMode::Ranked1v1),
        format_label: fmt.clone(),
        tier_index: Some(ranked_tier_index(p2_rank.league)),
        player_rank: rank_name(p2_rank, lang),
        player_elo: Phrase::RankedElo.fill(lang, &["2118"]),
        season_record: format_record(
            Phrase::ProfileSeason,
            Record {
                games: 64,
                wins: 43,
                losses: 21,
                draws: 0,
            },
            lang,
        ),
        career_record: format_record(
            Phrase::ProfileCareer,
            Record {
                games: 540,
                wins: 346,
                losses: 190,
                draws: 4,
            },
            lang,
        ),
        player_awards: vec![
            Honour {
                label: format!(
                    "{} · {finish}",
                    rank_name(rank(League::Champion, None, Some(3)), lang)
                ),
                badge: badge(rank(League::Champion, None, Some(3)), false),
                gold: true,
            },
            Honour {
                label: format!(
                    "{} · {peak}",
                    rank_name(rank(League::Grandmaster, None, None), lang)
                ),
                badge: badge(rank(League::Grandmaster, None, None), false),
                gold: true,
            },
        ],
        deck_name: Phrase::ArrivalPrivateDeck.text(lang).into(),
        deck_private: true,
        deck_rank: standing_label(p2_deck_rank, 2034, lang),
        deck_record: format_record(
            Phrase::ProfileDeck,
            Record {
                games: 35,
                wins: 25,
                losses: 10,
                draws: 0,
            },
            lang,
        ),
        deck_awards: vec![Honour {
            label: format!("{} · {finish}", rank_name(p2_deck_rank, lang)),
            badge: badge(p2_deck_rank, true),
            gold: true,
        }],
        player_badge: badge(p2_rank, false),
        player_frame: RankArt::frame(league_name(p2_rank.league, Lang::En), None, None),
        deck_badge: badge(p2_deck_rank, true),
    };

    if matches!(mode, super::super::DevPreviewMode::Ranked1v1) {
        return vec![p1, p2];
    }

    let cmd = format_name(Format::Commander, lang).to_owned();
    let gold_r = rank(League::Gold, Some(2), None);
    let silver_r = rank(League::Silver, Some(1), None);
    let p3 = Seat {
        handle: "Haus-KI · Taktiker".into(),
        own: false,
        local_ai: true,
        ai: Some(AiKind::House),
        identity_badge: Phrase::ArrivalSeatAi.text(lang).into(),
        is_ranked: false,
        format_label: cmd.clone(),
        tier_index: Some(ranked_tier_index(gold_r.league)),
        player_rank: rank_name(gold_r, lang),
        player_elo: Phrase::RankedElo.fill(lang, &["1685"]),
        season_record: format_record(
            Phrase::ProfileSeason,
            Record {
                games: 22,
                wins: 13,
                losses: 9,
                draws: 0,
            },
            lang,
        ),
        career_record: String::new(),
        player_awards: vec![Honour {
            label: format!("{} · {peak}", rank_name(gold_r, lang)),
            badge: badge(gold_r, false),
            gold: true,
        }],
        deck_name: "Allytifact".into(),
        deck_private: false,
        deck_rank: cmd.clone(),
        deck_record: String::new(),
        deck_awards: Vec::new(),
        player_badge: badge(gold_r, false),
        player_frame: RankArt::frame(league_name(gold_r.league, Lang::En), gold_r.division, None),
        deck_badge: None,
    };
    let p4 = Seat {
        handle: "Lukas#1904".into(),
        own: false,
        local_ai: false,
        ai: None,
        identity_badge: Phrase::ProfilePlayer.text(lang).into(),
        is_ranked: false,
        format_label: cmd.clone(),
        tier_index: Some(ranked_tier_index(silver_r.league)),
        player_rank: rank_name(silver_r, lang),
        player_elo: Phrase::RankedElo.fill(lang, &["1490"]),
        season_record: format_record(
            Phrase::ProfileSeason,
            Record {
                games: 15,
                wins: 8,
                losses: 7,
                draws: 0,
            },
            lang,
        ),
        career_record: String::new(),
        player_awards: vec![Honour {
            label: format!("{} · {finish}", rank_name(silver_r, lang)),
            badge: badge(silver_r, false),
            gold: false,
        }],
        deck_name: "Selesnya Tokens".into(),
        deck_private: false,
        deck_rank: cmd,
        deck_record: String::new(),
        deck_awards: Vec::new(),
        player_badge: badge(silver_r, false),
        player_frame: RankArt::frame(
            league_name(silver_r.league, Lang::En),
            silver_r.division,
            None,
        ),
        deck_badge: None,
    };
    vec![p1, p2, p3, p4]
}
