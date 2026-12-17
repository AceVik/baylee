use super::{Lang, Phrase, RankArt, SeasonStats, Seat};
use crate::feltmat::ranked_tier_index;
use crate::lobby::{
    LobbyState,
    central::Handle as CentralHandle,
    ranked::{format_name, league_name, native::RankedSocket, rank_name},
    ranked_profile::{Book, Profile},
};
use baylee_account::ranked::{
    DeckPreview, Format, Id, League, PreviewSource, Rank, Standing, Track,
};
use baylee_client_core::{aiplayers::AiBadge, lobby::GameSeat};
use bevy::prelude::*;
use std::sync::mpsc;

pub(super) type Sources<'w, 's> = (
    Option<Res<'w, RankedSocket>>,
    Option<Res<'w, Book>>,
    Local<'s, DeckRead>,
);

/// One optional Central read for the exact local deck. When the Ranked desk
/// preview is preserved across queue join (`ArrivalDeck.rating`), this settles
/// immediately with zero network round-trip; otherwise it falls back cleanly
/// and mutates the reserved deck slot in place without rebuilding the DOM.
#[derive(Default)]
pub(in crate::arrival) struct DeckRead {
    bound: Option<(Id, CentralHandle)>,
    pending: Option<mpsc::Receiver<Option<DeckPreview>>>,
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
                    .filter(CentralHandle::is_active),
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
            self.pending = None;
            self.tried = true;
            return;
        }
        self.collect_reply();
        if self.tried || now < self.retry_at {
            return;
        }
        let format = socket.format;
        let pool = deck.pool.clone();
        let (reply, pending) = mpsc::sync_channel(1);
        if owner.submit(move |account| {
            let result = account
                .preview_ranked_deck(format, pool.to_vec())
                .ok()
                .filter(|preview| preview.format == format);
            let _ = reply.send(result);
        }) {
            self.pending = Some(pending);
            self.tried = true;
        } else {
            self.retry_at = now + 0.5;
        }
    }

    // A worker exiting without a reply must settle the optional read too.
    fn collect_reply(&mut self) {
        let Some(pending) = &self.pending else {
            return;
        };
        match pending.try_recv() {
            Ok(rating) => self.rating = rating,
            Err(mpsc::TryRecvError::Disconnected) => (),
            Err(mpsc::TryRecvError::Empty) => return,
        }
        self.pending = None;
    }

    pub(super) fn pending(&self) -> bool {
        // A full Central queue schedules a retry. Keep it inside the same
        // bounded staging window, even while no receiver has been installed.
        self.pending.is_some() || (!self.tried && self.retry_at > 0.)
    }

    pub(super) fn value(&self) -> Option<DeckPreview> {
        self.rating
    }
}

pub(super) struct Details<'a> {
    pub(super) socket: Option<&'a RankedSocket>,
    pub(super) book: Option<&'a Book>,
    pub(super) deck: Option<DeckPreview>,
    pub(super) deck_pending: bool,
    pub(super) lobby: Option<&'a LobbyState>,
}

pub(super) fn confirmed_pair(seats: &[Seat]) -> bool {
    matches!(seats, [a, b] if a.own != b.own)
        && seats
            .iter()
            .all(|seat| seat.is_ranked && !matches!(super::display_handle(seat).trim(), "" | "…"))
}

impl Details<'_> {
    /// A valid profile can have no standings. Use the book's read state, never
    /// a blank rank label, to decide whether more data can arrive before reveal.
    pub(super) fn pending(&self, seats: &[Seat]) -> bool {
        let Some(lobby) = self.lobby else {
            return false;
        };
        let ranked = self.socket.is_some();
        if !ranked && (lobby.lobby.offline() || lobby.lobby.table().is_some_and(|hand| hand.local))
        {
            return false;
        }
        if ranked && self.deck_pending && self.deck.is_none() && seats.iter().any(|seat| seat.own) {
            return true;
        }
        self.book.is_some_and(|book| {
            seats
                .iter()
                .any(|seat| book.arrival_pending(&seat.handle, ranked && seat.own))
        })
    }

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
        apply_deck_section(
            seat,
            self.socket,
            self.deck,
            profile,
            self.lobby,
            format,
            lang,
        );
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
    seat.season_stats = (s.games > 0).then_some(SeasonStats {
        games: s.games,
        wins: s.wins,
        losses: s.losses,
        draws: s.draws,
    });
}

fn apply_deck_section(
    seat: &mut Seat,
    socket: Option<&RankedSocket>,
    deck_preview: Option<DeckPreview>,
    profile: Option<&Profile>,
    lobby: Option<&LobbyState>,
    format: Option<Format>,
    lang: Lang,
) {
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
                seat.deck_tier_index = Some(ranked_tier_index(preview.rank.league));
                if preview.rank.league == League::Unranked {
                    seat.deck_rank = if preview.placement_games > 0 {
                        Phrase::RankedPlacements.fill(lang, &[&preview.placement_games.to_string()])
                    } else {
                        Phrase::RankedUnranked.text(lang).into()
                    };
                    seat.deck_elo.clear();
                } else {
                    seat.deck_rank = rank_name(preview.rank, lang);
                    seat.deck_elo = Phrase::RankedElo.fill(lang, &[&preview.elo.to_string()]);
                }
                if preview.source == PreviewSource::Recorded
                    && let Some(d) = best_deck
                    && d.games > 0
                {
                    seat.deck_stats = Some(SeasonStats {
                        games: d.games,
                        wins: d.wins,
                        losses: d.losses,
                        draws: d.draws,
                    });
                    seat.deck_subtitle.clear();
                } else {
                    seat.deck_stats = None;
                    seat.deck_subtitle = if preview.source == PreviewSource::Recorded {
                        format_name(preview.format, lang).into()
                    } else {
                        Phrase::ArrivalDeckRating.text(lang).into()
                    };
                }
            } else if let Some(d) = best_deck {
                apply_deck_standing(seat, d, lang);
            } else {
                seat.deck_rank = format_name(socket.format, lang).into();
                seat.deck_elo.clear();
            }
        } else {
            seat.deck_name = Phrase::ArrivalPrivateDeck.text(lang).into();
            seat.deck_private = true;
            seat.deck_art_path = None;
            if let Some(d) = best_deck {
                apply_deck_standing(seat, d, lang);
            } else {
                seat.deck_rank = format_name(socket.format, lang).into();
                seat.deck_elo.clear();
            }
        }
    } else if let Some(d) = best_deck {
        apply_deck_standing(seat, d, lang);
    } else if let Some(format) = format {
        seat.deck_rank = format_name(format, lang).into();
        seat.deck_elo.clear();
    }

    // Resolve featured/commander card artwork for non-private local decks when available.
    resolve_local_deck_art(seat, lobby);
}

fn resolve_local_deck_art(seat: &mut Seat, lobby: Option<&LobbyState>) {
    if seat.deck_private || seat.deck_art_path.is_some() {
        return;
    }
    let Some(lobby) = lobby else {
        return;
    };
    let matched = if seat.own {
        lobby
            .lobby
            .played_deck()
            .or_else(|| lobby.lobby.next_deck())
            .filter(|d| seat.deck_name.is_empty() || d.name == seat.deck_name)
            .or_else(|| {
                lobby
                    .lobby
                    .decks()
                    .iter()
                    .find(|d| d.name == seat.deck_name)
            })
            .or_else(|| {
                lobby
                    .lobby
                    .played_deck()
                    .or_else(|| lobby.lobby.next_deck())
            })
    } else {
        lobby
            .lobby
            .decks()
            .iter()
            .find(|d| !seat.deck_name.is_empty() && d.name == seat.deck_name)
    };
    if let Some(art) = matched.and_then(baylee_client_core::lobby::DeckSummary::art) {
        seat.deck_art_path = Some(art.url);
    }
}

fn apply_deck_standing(seat: &mut Seat, d: &Standing, lang: Lang) {
    seat.deck_badge = badge(d.rank, true);
    seat.deck_tier_index = Some(ranked_tier_index(d.rank.league));
    if d.rank.league == League::Unranked {
        seat.deck_rank = if d.placement_games > 0 {
            Phrase::RankedPlacements.fill(lang, &[&d.placement_games.to_string()])
        } else {
            format_name(d.format, lang).into()
        };
        seat.deck_elo.clear();
    } else {
        seat.deck_rank = rank_name(d.rank, lang);
        seat.deck_elo = Phrase::RankedElo.fill(lang, &[&d.elo.to_string()]);
    }
    seat.deck_stats = (d.games > 0).then_some(SeasonStats {
        games: d.games,
        wins: d.wins,
        losses: d.losses,
        draws: d.draws,
    });
    if seat.deck_stats.is_none() {
        seat.deck_subtitle = format_name(d.format, lang).into();
    } else {
        seat.deck_subtitle.clear();
    }
}

pub(super) fn badge(rank: Rank, deck: bool) -> Option<RankArt> {
    RankArt::badge(
        league_name(rank.league, Lang::En),
        rank.division,
        deck,
        rank.champion_place.map(u32::from),
    )
}

pub(super) fn warm_seat_art(seats: &[Seat], server: &AssetServer) -> Vec<Handle<Image>> {
    seats
        .iter()
        .flat_map(|seat| [seat.player_badge, seat.player_frame, seat.deck_badge])
        .flatten()
        .filter_map(|art| art.warm(server))
        .collect()
}

#[cfg(feature = "dev-control")]
#[allow(clippy::too_many_lines)]
pub(super) fn dev_preview_seats(mode: super::super::DevPreviewMode, lang: Lang) -> Vec<Seat> {
    use super::super::DevPreviewMode;
    use baylee_client_core::aiplayers::AiKind;

    struct Fixture<'a> {
        handle: &'a str,
        own: bool,
        ai: Option<AiKind>,
        team: Option<u8>,
        p_league: League,
        p_div: Option<u8>,
        p_place: Option<u8>,
        p_elo: u32,
        p_record: (u32, u32, u32),
        deck_name: &'a str,
        deck_private: bool,
        deck_art: Option<&'a str>,
        d_league: League,
        d_div: Option<u8>,
        d_elo: u32,
        d_record: (u32, u32, u32),
    }

    let is_ranked = matches!(mode, DevPreviewMode::Ranked1v1);
    let fmt = format_name(
        if matches!(mode, DevPreviewMode::Ranked1v1) {
            Format::Standard
        } else {
            Format::Commander
        },
        lang,
    )
    .to_owned();

    let build = |f: Fixture<'_>| -> Seat {
        let p_rank = Rank {
            league: f.p_league,
            division: f.p_div,
            champion_place: f.p_place,
        };
        let d_rank = Rank {
            league: f.d_league,
            division: f.d_div,
            champion_place: None,
        };
        let (pw, pl, pd) = f.p_record;
        let (dw, dl, dd) = f.d_record;
        Seat {
            handle: f.handle.into(),
            own: f.own,
            ai: f.ai,
            team: f.team,
            team_name: None,
            is_ranked,
            format_label: fmt.clone(),
            tier_index: Some(ranked_tier_index(p_rank.league)),
            player_rank: rank_name(p_rank, lang),
            player_elo: Phrase::RankedElo.fill(lang, &[&f.p_elo.to_string()]),
            season_stats: Some(SeasonStats {
                games: pw + pl + pd,
                wins: pw,
                losses: pl,
                draws: pd,
            }),
            deck_name: if f.deck_private {
                Phrase::ArrivalPrivateDeck.text(lang).into()
            } else {
                f.deck_name.into()
            },
            deck_private: f.deck_private,
            deck_art_path: (!f.deck_private)
                .then(|| f.deck_art.map(str::to_owned))
                .flatten(),
            deck_tier_index: Some(ranked_tier_index(d_rank.league)),
            deck_rank: rank_name(d_rank, lang),
            deck_elo: Phrase::RankedElo.fill(lang, &[&f.d_elo.to_string()]),
            deck_stats: Some(SeasonStats {
                games: dw + dl + dd,
                wins: dw,
                losses: dl,
                draws: dd,
            }),
            deck_subtitle: String::new(),
            player_badge: badge(p_rank, false),
            player_frame: RankArt::frame(
                league_name(p_rank.league, Lang::En),
                p_rank.division,
                p_rank.champion_place.map(u32::from),
            ),
            deck_badge: badge(d_rank, true),
        }
    };

    let roster = [
        Fixture {
            handle: "Viktor#4201",
            own: true,
            ai: None,
            team: None,
            p_league: League::Diamond,
            p_div: Some(2),
            p_place: None,
            p_elo: 1942,
            p_record: (31, 16, 1),
            deck_name: "Azorius Tempo Control",
            deck_private: false,
            deck_art: Some("tower/scenes/daily.png"),
            d_league: League::Platinum,
            d_div: Some(1),
            d_elo: 1875,
            d_record: (19, 9, 0),
        },
        Fixture {
            handle: "Klara#8819",
            own: false,
            ai: None,
            team: None,
            p_league: League::Master,
            p_div: None,
            p_place: None,
            p_elo: 2118,
            p_record: (43, 21, 0),
            deck_name: "",
            deck_private: true,
            deck_art: None,
            d_league: League::Diamond,
            d_div: Some(1),
            d_elo: 2034,
            d_record: (25, 10, 0),
        },
        Fixture {
            handle: "Haus-KI · Taktiker",
            own: false,
            ai: Some(AiKind::House),
            team: None,
            p_league: League::Gold,
            p_div: Some(2),
            p_place: None,
            p_elo: 1685,
            p_record: (18, 11, 1),
            deck_name: "Allytifact",
            deck_private: false,
            deck_art: Some("tower/scenes/tower.png"),
            d_league: League::Gold,
            d_div: Some(3),
            d_elo: 1620,
            d_record: (12, 7, 1),
        },
        Fixture {
            handle: "Claude · Archivist",
            own: false,
            ai: Some(AiKind::Model),
            team: None,
            p_league: League::Platinum,
            p_div: Some(2),
            p_place: None,
            p_elo: 1814,
            p_record: (26, 14, 2),
            deck_name: "Esper Control",
            deck_private: false,
            deck_art: Some("tower/scenes/weekly.png"),
            d_league: League::Platinum,
            d_div: Some(3),
            d_elo: 1768,
            d_record: (17, 10, 1),
        },
        Fixture {
            handle: "Baylee AI · Alpha",
            own: false,
            ai: Some(AiKind::Net),
            team: None,
            p_league: League::Grandmaster,
            p_div: None,
            p_place: None,
            p_elo: 2265,
            p_record: (52, 18, 1),
            deck_name: "Izzet Spellslinger",
            deck_private: false,
            deck_art: Some("tower/scenes/ranked-arena.png"),
            d_league: League::Master,
            d_div: None,
            d_elo: 2180,
            d_record: (31, 11, 0),
        },
        Fixture {
            handle: "Lukas#1904",
            own: false,
            ai: None,
            team: None,
            p_league: League::Silver,
            p_div: Some(1),
            p_place: None,
            p_elo: 1490,
            p_record: (14, 10, 1),
            deck_name: "Selesnya Tokens",
            deck_private: false,
            deck_art: Some("scenes/sanctuary-world.png"),
            d_league: League::Bronze,
            d_div: Some(1),
            d_elo: 1425,
            d_record: (9, 6, 0),
        },
        Fixture {
            handle: "Mira#5520",
            own: false,
            ai: None,
            team: None,
            p_league: League::Champion,
            p_div: None,
            p_place: Some(2),
            p_elo: 2410,
            p_record: (61, 15, 2),
            deck_name: "",
            deck_private: true,
            deck_art: None,
            d_league: League::Grandmaster,
            d_div: None,
            d_elo: 2305,
            d_record: (38, 10, 1),
        },
        Fixture {
            handle: "Nora#3178",
            own: false,
            ai: None,
            team: None,
            p_league: League::Bronze,
            p_div: Some(2),
            p_place: None,
            p_elo: 1320,
            p_record: (11, 9, 2),
            deck_name: "Golgari Graveyard",
            deck_private: false,
            deck_art: Some("scenes/tavern-lobby.png"),
            d_league: League::Iron,
            d_div: Some(1),
            d_elo: 1265,
            d_record: (8, 7, 1),
        },
    ];

    let mut roster = roster;
    if let DevPreviewMode::Seats { count, teams } = mode {
        // Keep the three AI kinds visible even in a four-seat free-for-all.
        if matches!(count, 3 | 4) && teams == [0; 8] {
            roster[1..5].rotate_left(1);
        }
        for (seat, team) in roster.iter_mut().zip(teams) {
            seat.team = (team != 0).then_some(team);
        }
    }
    roster
        .into_iter()
        .take(usize::from(mode.count()))
        .map(build)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queue_backpressure_counts_as_a_pending_preview_until_the_retry_settles() {
        let mut deck = DeckRead::default();
        assert!(!deck.pending());
        deck.retry_at = 0.5;
        assert!(deck.pending());
        deck.tried = true;
        assert!(!deck.pending());
    }

    #[test]
    fn an_empty_reply_or_lost_worker_settles_the_optional_preview() {
        for reply in [false, true] {
            let (send, receive) = mpsc::sync_channel(1);
            let mut deck = DeckRead {
                pending: Some(receive),
                tried: true,
                ..DeckRead::default()
            };
            deck.collect_reply();
            assert!(deck.pending());
            if reply {
                send.send(None).expect("receiver is alive");
            }
            drop(send);
            deck.collect_reply();
            assert!(!deck.pending());
            assert!(deck.value().is_none());
            assert!(deck.tried);
        }
    }

    #[test]
    fn only_a_local_ranked_seat_waits_for_its_preview() {
        let socket = RankedSocket {
            generation: 1,
            look: None,
            match_id: *uuid::Uuid::now_v7().as_bytes(),
            game_id: *uuid::Uuid::now_v7().as_bytes(),
            protected: true,
            seat: 0,
            opponent_ai: None,
            format: Format::Standard,
            arrival_deck: Some(crate::lobby::ranked::native::ArrivalDeck {
                name: "Test".into(),
                rating: None,
                pool: std::sync::Arc::default(),
            }),
        };
        let lobby = LobbyState::default();
        let mut details = Details {
            socket: Some(&socket),
            book: None,
            deck: None,
            deck_pending: true,
            lobby: Some(&lobby),
        };
        let mut seats = details.waiting_seats(Lang::En);
        assert!(!confirmed_pair(&seats));
        seats[0].handle = "First#0001".into();
        assert!(!confirmed_pair(&seats));
        seats[1].handle = "Second#0002".into();
        assert!(confirmed_pair(&seats));
        assert!(!confirmed_pair(&seats[1..]));
        assert!(details.pending(&seats));
        assert!(!details.pending(&seats[1..]));
        details.deck_pending = false;
        assert!(!details.pending(&seats));
    }
}
