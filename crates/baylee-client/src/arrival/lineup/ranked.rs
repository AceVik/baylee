use super::{Lang, Phrase, RankArt, SeasonStats, Seat};
use crate::lobby::{
    LobbyState,
    central::Handle as CentralHandle,
    ranked::{
        format_name,
        native::{RankedSocket, RoomRating},
        rank_name,
    },
    ranked_profile::{Book, MatchDeck, Profile, RoomDecks, badge, deck_frame, frame},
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
    Option<Res<'w, RoomRating>>,
    Option<Res<'w, RoomDecks>>,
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
            .filter(|s| MatchDeck::read(s, s.seat, None).standing.is_none())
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
        if owner.submit(async move |account| {
            let result = account
                .preview_ranked_deck(format, pool.to_vec())
                .await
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
    pub(super) room_rating: Option<(&'a RoomRating, &'a str)>,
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
        // Give the first match-scoped deck reply the same bounded staging
        // window as portraits and ranks. A refusal settles it, and so does a
        // reply without the other seat's title.
        if self.socket.is_some_and(|s| !s.decks_heard) && lobby.has_central_account() {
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
                self.seat(index, &mut seat, None, None, lang);
                seat
            })
            .collect()
    }

    pub(super) fn seat(
        &self,
        index: u8,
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
        let standing = profile.and_then(|p| p.player_standing(rank_format));

        apply_player_standing(seat, standing, rank_format.is_none(), lang);
        self.deck_section(index, seat, listed, lang);
    }

    fn deck_section(&self, index: u8, seat: &mut Seat, listed: Option<&GameSeat>, lang: Lang) {
        // A public profile describes a player's best deck, never the one
        // selected for this table. It cannot supply this deck's record.
        clear_deck_rating(seat);
        let (name, format, preview) = if let Some(socket) = self.socket {
            // A Ranked queue freezes a separate deck. Ignore the lobby's
            // last selected casual deck even on the first loading frame.
            seat.deck_art_path = None;
            let deck = MatchDeck::read(socket, index, self.deck);
            let name = deck
                .name
                .or_else(|| listed.map(|c| c.deck.as_str()).filter(|n| !n.is_empty()));
            name.unwrap_or_else(|| Phrase::ArrivalDeckUndisclosed.text(lang))
                .clone_into(&mut seat.deck_name);
            if let Some(s) = deck.standing {
                apply_recorded(seat, s.rank, s.placement_games, s.elo, lang);
                seat.deck_stats = season_stats(s);
            }
            (
                name.unwrap_or_default(),
                socket.format.as_str(),
                deck.preview,
            )
        } else if !seat.own {
            seat.deck_art_path = None;
            return;
        } else if let Some(chair) = listed.filter(|chair| !chair.deck.is_empty()) {
            let preview = self.room_rating.and_then(|(rating, game)| {
                rating.for_seat(game, chair.seat, &chair.deck, &chair.format)
            });
            (chair.deck.as_str(), chair.format.as_str(), preview)
        } else {
            return;
        };
        if let Some(preview) = preview.filter(|p| p.format.as_str() == format) {
            apply_preview(seat, preview, lang);
        }
        if seat.own
            && let Some(lobby) = self.lobby
        {
            seat.deck_art_path = selected_art(lobby.lobby.decks(), name, format);
        }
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
        }
        return;
    };
    let rank = s.rank;
    seat.player_badge = badge(rank, Track::Player);
    seat.player_frame = frame(rank);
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
    seat.season_stats = season_stats(s);
}

fn season_stats(s: &Standing) -> Option<SeasonStats> {
    (s.games > 0).then_some(SeasonStats {
        games: s.games,
        wins: s.wins,
        losses: s.losses,
        draws: s.draws,
    })
}

/// Resolve only a unique match on the local player's shelf. A listing
/// carries a name and format, with no globally unique deck identifier.
fn selected_art(
    decks: &[baylee_client_core::lobby::DeckSummary],
    name: &str,
    format: &str,
) -> Option<String> {
    if name.is_empty() {
        return None;
    }
    let mut matching = decks
        .iter()
        .filter(|deck| deck.name == name && deck.format == format);
    let selected = matching.next()?;
    if matching.next().is_some() {
        return None;
    }
    Some(selected.art()?.url)
}

fn clear_deck_rating(seat: &mut Seat) {
    seat.deck_rank.clone_from(&seat.format_label);
    seat.deck_elo.clear();
    seat.deck_subtitle.clear();
    seat.deck_stats = None;
    seat.deck_frame = None;
    seat.deck_badge = None;
}

fn apply_preview(seat: &mut Seat, preview: DeckPreview, lang: Lang) {
    if preview.source == PreviewSource::Recorded {
        apply_recorded(
            seat,
            preview.rank,
            preview.placement_games,
            preview.elo,
            lang,
        );
    } else {
        let elo = Phrase::RankedElo.fill(lang, &[&preview.elo.to_string()]);
        // The narrow two-line plate omits the subtitle, so the estimate
        // marker must travel with the number too.
        seat.deck_rank = format!("≈ {elo}");
        seat.deck_subtitle = Phrase::ArrivalDeckRating.text(lang).into();
    }
}

fn apply_recorded(seat: &mut Seat, rank: Rank, placements: u8, elo: i32, lang: Lang) {
    if rank.league == League::Unranked {
        seat.deck_rank = if placements > 0 {
            Phrase::RankedPlacements.fill(lang, &[&placements.to_string()])
        } else {
            Phrase::RankedUnranked.text(lang).into()
        };
    } else {
        seat.deck_badge = badge(rank, Track::Deck);
        // The card fan is shared by every Champion, but the mount has
        // distinct podium engravings. Never derive it from that badge.
        seat.deck_frame = deck_frame(rank);
        seat.deck_rank = rank_name(rank, lang);
        seat.deck_elo = Phrase::RankedElo.fill(lang, &[&elo.to_string()]);
    }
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
            player_rank: rank_name(p_rank, lang),
            player_elo: Phrase::RankedElo.fill(lang, &[&f.p_elo.to_string()]),
            season_stats: Some(SeasonStats {
                games: pw + pl + pd,
                wins: pw,
                losses: pl,
                draws: pd,
            }),
            deck_name: f.deck_name.into(),
            deck_art_path: f.deck_art.map(str::to_owned),
            deck_rank: rank_name(d_rank, lang),
            deck_elo: Phrase::RankedElo.fill(lang, &[&f.d_elo.to_string()]),
            deck_stats: Some(SeasonStats {
                games: dw + dl + dd,
                wins: dw,
                losses: dl,
                draws: dd,
            }),
            deck_subtitle: String::new(),
            player_badge: badge(p_rank, Track::Player),
            player_frame: frame(p_rank),
            deck_badge: badge(d_rank, Track::Deck),
            deck_frame: deck_frame(d_rank),
        }
    };

    let roster = [
        Fixture {
            handle: "Vesper#4201",
            own: true,
            ai: None,
            team: None,
            p_league: League::Diamond,
            p_div: Some(2),
            p_place: None,
            p_elo: 1942,
            p_record: (31, 16, 1),
            deck_name: "Azorius Tempo Control",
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
            deck_name: "Temur Cascade",
            deck_art: Some("tower/scenes/ranked-arena.png"),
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
            deck_name: "Boros Rally",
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

    fn standard_socket() -> RankedSocket {
        RankedSocket {
            arrival_deck: Some(crate::lobby::ranked::native::ArrivalDeck {
                name: "Test".into(),
                rating: None,
                pool: std::sync::Arc::default(),
            }),
            ..RankedSocket::for_test()
        }
    }

    fn preview(source: PreviewSource) -> DeckPreview {
        DeckPreview {
            format: Format::Standard,
            source,
            elo: 1745,
            edit_loss: 0,
            rank: Rank {
                league: League::Gold,
                division: Some(2),
                champion_place: None,
            },
            placement_games: 10,
            changed_copies: 0,
            compared_copies: 60,
        }
    }

    #[test]
    fn ranked_opponent_uses_only_the_named_match_deck_and_its_own_season() {
        let mut socket = standard_socket();
        socket.seat = 1;
        let rating = preview(PreviewSource::Recorded);
        let exact = Standing {
            format: Format::Standard,
            track: Track::Deck,
            deck: Some([2; 32]),
            elo: 1884,
            games: 12,
            wins: 9,
            losses: 2,
            draws: 1,
            career: baylee_account::ranked::Record::default(),
            placement_games: 10,
            rank: rating.rank,
        };
        let seats = |socket: &RankedSocket| {
            Details {
                socket: Some(socket),
                book: None,
                deck: Some(rating),
                deck_pending: false,
                room_rating: None,
                lobby: None,
            }
            .waiting_seats(Lang::En)
        };
        for (track, format) in [
            (Track::Player, Format::Standard),
            (Track::Deck, Format::Commander),
            (Track::Deck, Format::Standard),
        ] {
            socket.decks[0] = Some(crate::lobby::ranked::SeatDeck {
                title: Some("Temur Cascade".into()),
                standing: Some(Standing {
                    track,
                    format,
                    ..exact.clone()
                }),
            });
            let pair = seats(&socket);
            assert_eq!(pair[1].deck_name, "Test");
            assert_eq!(pair[1].deck_elo, "1745 Elo");
            let away = &pair[0];
            assert_eq!(away.deck_name, "Temur Cascade");
            assert!(away.deck_art_path.is_none());
            if track == Track::Deck && format == socket.format {
                assert_eq!(away.deck_frame, deck_frame(rating.rank));
                assert_eq!(away.deck_badge, badge(rating.rank, Track::Deck));
                assert_eq!(away.deck_elo, "1884 Elo");
                assert_eq!(away.deck_stats, season_stats(&exact));
            } else {
                assert!(away.deck_frame.is_none() && away.deck_badge.is_none());
                assert!(away.deck_elo.is_empty() && away.deck_stats.is_none());
            }
        }
    }

    #[test]
    fn only_a_recorded_rating_for_the_active_ranked_deck_can_paint_its_frame() {
        let socket = standard_socket();
        let mut details = Details {
            socket: Some(&socket),
            book: None,
            deck: Some(preview(PreviewSource::Recorded)),
            deck_pending: false,
            room_rating: None,
            lobby: None,
        };
        let mut seat = super::super::seat("Hero", true, false, None, None, Lang::En);
        seat.deck_art_path = Some("old-casual-deck.png".into());
        details.seat(0, &mut seat, None, None, Lang::En);
        assert_eq!(seat.deck_name, "Test");
        assert!(seat.deck_art_path.is_none());
        assert!(seat.deck_badge.is_some());
        assert_eq!(seat.deck_badge, RankArt::badge("gold", Some(2), true, None));
        assert!(seat.deck_stats.is_none());
        for source in [PreviewSource::New, PreviewSource::Inherited] {
            details.deck = Some(preview(source));
            details.seat(0, &mut seat, None, None, Lang::En);
            assert!(seat.deck_badge.is_none() && seat.deck_frame.is_none());
            assert!(seat.deck_elo.is_empty());
            assert!(seat.deck_rank.starts_with('≈') && seat.deck_rank.contains("1745"));
            assert_eq!(seat.deck_subtitle, Phrase::ArrivalDeckRating.text(Lang::En));
        }
        details.deck = Some(DeckPreview {
            format: Format::Commander,
            ..preview(PreviewSource::Recorded)
        });
        details.seat(0, &mut seat, None, None, Lang::En);
        assert!(seat.deck_badge.is_none());
        assert!(seat.deck_subtitle.is_empty());
        assert_eq!(seat.deck_rank, format_name(Format::Standard, Lang::En));
    }

    #[test]
    fn deck_podium_changes_the_engraving_without_changing_the_badge_or_player() {
        let mut seat = super::super::seat("Hero", true, false, None, None, Lang::En);
        let player = RankArt::frame("gold", Some(3), None);
        seat.player_frame = player;
        let mut rating = preview(PreviewSource::Recorded);
        rating.rank = Rank {
            league: League::Champion,
            division: None,
            champion_place: None,
        };
        for place in [None, Some(3), Some(2), Some(1)] {
            rating.rank.champion_place = place;
            apply_preview(&mut seat, rating, Lang::En);
            assert_eq!(
                seat.deck_badge,
                RankArt::badge("champion", None, true, None)
            );
            assert_eq!(
                seat.deck_frame,
                RankArt::deck_frame("champion", None, place.map(u32::from))
            );
            assert_eq!(seat.player_frame, player);
        }
        clear_deck_rating(&mut seat);
        assert!(seat.deck_frame.is_none() && seat.deck_badge.is_none());
    }

    #[test]
    fn artwork_requires_one_local_match_in_the_chosen_format() {
        let deck = baylee_client_core::lobby::DeckSummary {
            name: "Test".into(),
            format: "standard".into(),
            signature: Some(baylee_core::deckdigest::Leader {
                scryfall_id: uuid::Uuid::now_v7().to_string(),
                artist: "Example".into(),
                ..default()
            }),
            ..default()
        };
        let shelf = std::slice::from_ref(&deck);
        assert!(selected_art(shelf, "Test", "standard").is_some());
        assert!(selected_art(shelf, "Test", "commander").is_none());
        assert!(selected_art(shelf, "Other", "standard").is_none());
        assert!(selected_art(&[deck.clone(), deck], "Test", "standard").is_none());
    }

    fn profile_with_an_unrelated_deck(handle: &str) -> Book {
        use baylee_account::ranked::{Record, Season};
        let standard = Standing {
            format: Format::Standard,
            track: Track::Player,
            deck: None,
            elo: 1470,
            games: 3,
            wins: 1,
            losses: 2,
            draws: 0,
            career: Record::default(),
            placement_games: 3,
            rank: Rank {
                league: League::Unranked,
                division: None,
                champion_place: None,
            },
        };
        let commander = Standing {
            format: Format::Commander,
            placement_games: 10,
            rank: Rank {
                league: League::Silver,
                division: Some(2),
                champion_place: None,
            },
            ..standard.clone()
        };
        let mut book = Book::default();
        book.seed_public(
            handle.into(),
            Profile {
                account: [1; 16],
                season: Season {
                    id: [2; 16],
                    name: "S1".into(),
                    starts: 0,
                    ends: None,
                },
                formats: vec![
                    Standing {
                        track: Track::Deck,
                        format: Format::Standard,
                        ..commander.clone()
                    },
                    standard,
                    commander,
                ],
                awards: vec![],
                ai: None,
            },
        );
        book
    }

    #[test]
    fn casual_loading_keeps_the_best_player_frame_when_a_different_deck_is_listed() {
        let handle = "Hero#0042";
        let book = profile_with_an_unrelated_deck(handle);
        let mut detail = Details {
            socket: None,
            book: Some(&book),
            deck: None,
            deck_pending: false,
            room_rating: None,
            lobby: None,
        };
        let chair = GameSeat {
            deck: "Test".into(),
            format: "standard".into(),
            ..default()
        };
        let make = || super::super::seat(handle, false, false, None, Some(&chair), Lang::En);
        let mut casual = make();
        detail.seat(1, &mut casual, Some(&chair), None, Lang::En);
        assert_eq!(casual.player_frame, RankArt::frame("silver", Some(2), None));
        assert_eq!(casual.deck_rank, format_name(Format::Standard, Lang::En));
        assert!(casual.deck_badge.is_none());
        assert!(casual.deck_stats.is_none());
        assert!(casual.deck_elo.is_empty());
        let socket = standard_socket();
        detail.socket = Some(&socket);
        detail.deck = Some(preview(PreviewSource::Recorded));
        let mut own = make();
        own.own = true;
        detail.seat(0, &mut own, Some(&chair), None, Lang::En);
        assert!(own.deck_badge.is_some());
        assert!(
            own.deck_stats.is_none(),
            "a profile record belongs to a different deck"
        );
        let mut ranked = make();
        ranked.deck_art_path = Some("unrelated.png".into());
        detail.seat(1, &mut ranked, Some(&chair), None, Lang::En);
        assert!(ranked.deck_art_path.is_none());
        assert_eq!(ranked.deck_name, "Test");
        assert!(ranked.deck_frame.is_none());
        assert!(ranked.deck_badge.is_none());
        assert!(ranked.deck_stats.is_none());
        assert!(ranked.deck_elo.is_empty());
        assert_eq!(ranked.player_frame, RankArt::frame("unranked", None, None));
        assert_eq!(
            ranked.player_rank,
            Phrase::RankedPlacements.fill(Lang::En, &["3"])
        );
    }

    #[cfg(feature = "dev-control")]
    #[test]
    fn eight_seat_preview_shows_every_deck_even_without_art() {
        let mode = crate::arrival::DevPreviewMode::Seats {
            count: 8,
            teams: [0; 8],
        };
        let seats = dev_preview_seats(mode, Lang::En);
        assert_eq!(seats.len(), 8);
        assert!(seats.iter().any(|s| s.deck_art_path.is_none()));
        for seat in seats {
            assert!(!seat.deck_name.is_empty());
            assert!(seat.deck_stats.is_some() && !seat.deck_elo.is_empty());
            assert!(seat.deck_badge.is_some() && seat.deck_frame.is_some());
        }
    }

    #[test]
    fn the_cover_waits_for_the_first_word_on_deck_titles_and_no_longer() {
        let mut lobby = LobbyState::default();
        crate::lobby::central::restored_for_test(&mut lobby, Vec::new());
        let pending = |socket: &RankedSocket| {
            let details = Details {
                socket: Some(socket),
                book: None,
                deck: None,
                deck_pending: false,
                room_rating: None,
                lobby: Some(&lobby),
            };
            details.pending(&details.waiting_seats(Lang::En))
        };
        let mut socket = standard_socket();
        assert!(pending(&socket));
        // An older Central refused, or the opponent has no title to show.
        socket.decks_heard = true;
        assert!(!pending(&socket));
        socket.decks[0] = Some(crate::lobby::ranked::SeatDeck {
            title: Some("Fjord".into()),
            standing: None,
        });
        assert!(!pending(&socket));
    }

    #[test]
    fn only_a_local_ranked_seat_waits_for_its_preview() {
        let socket = standard_socket();
        let lobby = LobbyState::default();
        let mut details = Details {
            socket: Some(&socket),
            book: None,
            deck: None,
            deck_pending: true,
            room_rating: None,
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
