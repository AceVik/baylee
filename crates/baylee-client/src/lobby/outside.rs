//! What the lobby, the chat and the report form tell the table
//! (`crate::outside`): who holds the keyboard, and what the chat has to say
//! on the tray. Written in [`TellTheTable`], after the chat's keys have
//! opened or shut its composer for this frame.

use bevy::prelude::*;

use crate::outside::{Behind, ChatNews, OuterKeys, TellTheTable};

/// The pages of the account that hold the keys while they are up.
#[cfg(not(target_arch = "wasm32"))]
#[derive(bevy::ecs::system::SystemParam)]
pub(crate) struct AccountPages<'w> {
    profile: Option<Res<'w, super::ranked_profile::Page>>,
    appearance: Option<Res<'w, super::deck_appearance::Page>>,
    advent: Option<Res<'w, super::advent::Book>>,
    invites: Option<Res<'w, super::invites::Invites>>,
}

#[cfg(not(target_arch = "wasm32"))]
impl AccountPages<'_> {
    fn profile(&self) -> bool {
        self.profile
            .as_deref()
            .is_some_and(super::ranked_profile::Page::holds_keys)
    }

    fn others(&self) -> bool {
        self.appearance
            .as_deref()
            .is_some_and(super::deck_appearance::Page::holds_keys)
            || self
                .advent
                .as_deref()
                .is_some_and(super::advent::Book::holds_keys)
            || self
                .invites
                .as_deref()
                .is_some_and(super::invites::Invites::holds_keys)
    }
}

/// Writes [`OuterKeys`], [`ChatNews`] and [`Behind`] from the interface's own
/// state.
#[allow(clippy::too_many_arguments)] // a Bevy system: what it reads, and the three it writes
pub(crate) fn tell_the_table(
    chat: Option<Res<crate::social::ChatUi>>,
    social: Option<Res<crate::social::SocialHost>>,
    desk: Option<Res<crate::report::ReportDesk>>,
    lobby: Option<Res<super::LobbyState>>,
    entrance: Option<Res<super::entrance::Entrance>>,
    #[cfg(not(target_arch = "wasm32"))] advent: Option<Res<crate::advent_duel::AdventDuel>>,
    #[cfg(not(target_arch = "wasm32"))] pages: AccountPages,
    mut keys: ResMut<OuterKeys>,
    mut news: ResMut<ChatNews>,
    mut behind: ResMut<Behind>,
) {
    #[cfg(not(target_arch = "wasm32"))]
    let (profile, account) = (pages.profile(), pages.others());
    #[cfg(target_arch = "wasm32")]
    let (profile, account) = (false, false);
    keys.set_if_neq(OuterKeys {
        chat: chat
            .as_deref()
            .is_some_and(crate::social::ChatUi::holds_keyboard),
        report: desk
            .as_deref()
            .is_some_and(crate::report::ReportDesk::holds_keyboard),
        profile,
        account,
        settings_over_table: super::table_settings::covers_the_table(lobby.as_deref()),
    });
    let machine = social
        .as_deref()
        .and_then(crate::social::SocialHost::machine);
    let (unread, urgent) = machine.map_or((0, false), |machine| {
        machine.unread_where(&baylee_client_core::social::TabFilter::standard(
            baylee_client_core::social::ChatTab::All,
        ))
    });
    news.set_if_neq(ChatNews {
        door: machine.is_some(),
        lit: chat.is_some_and(|ui| ui.open && !ui.minimised),
        unread,
        urgent,
    });
    behind.set_if_neq(Behind {
        lobby: lobby.is_some(),
        tower_run: lobby.as_deref().is_some_and(super::echoes::current),
        entrance: entrance.is_some_and(|e| e.active()),
        #[cfg(not(target_arch = "wasm32"))]
        advent_puzzle: advent.is_some_and(|a| a.is_active()),
        #[cfg(target_arch = "wasm32")]
        advent_puzzle: false,
    });
}

/// Drives the table's theme (`feltmat::ActiveTableTheme`) to
/// `TableTheme::Ranked` exclusively while a Ranked match is open, leaving
/// `Advent` and `Standard` games untouched: the highest confirmed league
/// among the seated players in the match's format, Unranked gold (11) during
/// placements.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn ranked_table_theme(
    theme: Option<ResMut<crate::feltmat::ActiveTableTheme>>,
    socket: Option<Res<super::ranked::native::RankedSocket>>,
    book: Option<Res<super::ranked_profile::Book>>,
    duel: Option<Res<crate::Duel>>,
    phase: Option<Res<State<crate::DuelPhase>>>,
) {
    use crate::feltmat::{TableTheme, ranked_tier_index};
    // A lobby without a duel behind it (its own tests) has no table to dress.
    let (Some(mut theme), Some(duel)) = (theme, duel) else {
        return;
    };
    if phase
        .as_deref()
        .is_some_and(|p| *p.get() == crate::DuelPhase::Closed)
    {
        return;
    }
    let Some(socket) = socket else {
        return;
    };
    let mut best_tier: Option<u8> = None;
    if let Some(book) = book.as_deref() {
        if let Some(own) = book.own_player(socket.format)
            && own.rank.league != baylee_account::ranked::League::Unranked
        {
            let idx = ranked_tier_index(own.rank.league);
            best_tier = Some(best_tier.map_or(idx, |prev| prev.max(idx)));
        }
        if let Some(statics) = duel.display_statics() {
            for identity in &statics.seats {
                if let Some(standing) =
                    book.arrival_player(&identity.display_name, Some(socket.format))
                    && standing.rank.league != baylee_account::ranked::League::Unranked
                {
                    let idx = ranked_tier_index(standing.rank.league);
                    best_tier = Some(best_tier.map_or(idx, |prev| prev.max(idx)));
                }
            }
        }
    }
    let want = TableTheme::Ranked {
        tier: best_tier.unwrap_or(11),
    };
    if theme.0 != want {
        theme.0 = want;
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn ranked_table_standings(
    mut stands: ResMut<crate::rank_art::table::Standings>,
    socket: Option<Res<super::ranked::native::RankedSocket>>,
    book: Option<Res<super::ranked_profile::Book>>,
    duel: Option<Res<crate::Duel>>,
    phase: Option<Res<State<crate::DuelPhase>>>,
) {
    use crate::rank_art::{RankArt, table::Standings};
    use baylee_account::ranked::{Rank, Track};
    let mut next = Standings::default();
    let live = phase
        .as_deref()
        .is_none_or(|phase| *phase.get() != crate::DuelPhase::Closed);
    if let (true, Some(socket), Some(book), Some(duel)) = (live, socket, book, duel)
        && let Some(statics) = duel.display_statics()
    {
        let frame = |rank: Rank, deck| {
            let league =
                crate::lobby::ranked::league_name(rank.league, baylee_client_core::i18n::Lang::En);
            let place = rank.champion_place.map(u32::from);
            if deck {
                RankArt::deck_frame(league, rank.division, place)
            } else {
                RankArt::frame(league, rank.division, place)
            }
        };
        for seat in &statics.seats {
            let Some(standing) = next.0.get_mut(usize::from(seat.player.get())) else {
                continue;
            };
            let own = seat.player.get() == socket.seat;
            let player = if own {
                book.own_player(socket.format)
            } else {
                book.arrival_player(&seat.display_name, Some(socket.format))
            };
            standing.player = player.and_then(|s| frame(s.rank, false));
            let public_deck = || {
                let profile = book.arrival_profile(&seat.display_name)?;
                profile
                    .formats
                    .iter()
                    .find(|s| s.track == Track::Deck && s.format == socket.format)
                    .map(|s| s.rank)
            };
            let deck = if own {
                socket
                    .arrival_deck
                    .as_ref()
                    .and_then(|d| d.rating)
                    .map(|d| d.rank)
                    .or_else(|| {
                        book.own_standing(socket.format, Track::Deck)
                            .map(|s| s.rank)
                    })
            } else {
                public_deck()
            };
            standing.deck = deck.and_then(|rank| frame(rank, true));
        }
    }
    stands.set_if_neq(next);
}

/// Lends the Advent book's fetched pictures to the table's cosmetics
/// (`event_cosmetics::Art`) when the book changes, and takes them back when no
/// book stands behind the table.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn lend_the_advent_art(
    book: Option<Res<super::advent::Book>>,
    art: Option<ResMut<crate::event_cosmetics::Art>>,
) {
    let Some(mut art) = art else {
        return;
    };
    let want = match book.as_ref() {
        Some(book) if book.is_changed() => crate::event_cosmetics::Art::lent(book.ready_images()),
        Some(_) => return,
        None => crate::event_cosmetics::Art::default(),
    };
    art.set_if_neq(want);
}

/// Installs the mirror in [`TellTheTable`].
pub(crate) fn install(app: &mut App) {
    crate::outside::install(app);
    app.add_systems(Update, tell_the_table.in_set(TellTheTable));
    #[cfg(not(target_arch = "wasm32"))]
    app.add_systems(Update, lend_the_advent_art.in_set(TellTheTable));
    #[cfg(not(target_arch = "wasm32"))]
    app.init_resource::<crate::rank_art::table::Standings>()
        .add_systems(Update, ranked_table_standings.in_set(TellTheTable));
    // Before the table draws its theme, as the duel's own systems are.
    #[cfg(not(target_arch = "wasm32"))]
    app.add_systems(
        Update,
        ranked_table_theme
            .before(crate::table::sync_table)
            .in_set(crate::DuelSet::Present)
            .run_if(not(in_state(crate::DuelPhase::Closed))),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::social::ChatUi;

    /// What the mirror tells the table after one frame of `setup`'s state.
    fn told(setup: impl FnOnce(&mut App)) -> (OuterKeys, ChatNews, Behind) {
        let mut app = App::new();
        crate::outside::install(&mut app);
        app.add_systems(Update, tell_the_table.in_set(TellTheTable));
        setup(&mut app);
        app.update();
        (
            *app.world().resource::<OuterKeys>(),
            *app.world().resource::<ChatNews>(),
            *app.world().resource::<Behind>(),
        )
    }

    /// The chat holds the keys only while one of its boxes has the caret, and
    /// on the frame it let go of it: an open window or drawer without one
    /// leaves the table its keys.
    #[test]
    fn the_chat_holds_the_keys_only_with_its_caret() {
        let holds = |ui: ChatUi| {
            told(|app| {
                app.insert_resource(ui);
            })
            .0
            .chat
        };
        assert!(!holds(ChatUi::default()));
        assert!(!holds(ChatUi {
            open: true,
            drawer: true,
            ..Default::default()
        }));
        assert!(holds(ChatUi {
            typing: true,
            ..Default::default()
        }));
        assert!(holds(ChatUi {
            swallow: true,
            ..Default::default()
        }));
    }

    /// The settings stand over the table from `stand_over_table` until they
    /// are put away.
    #[test]
    fn the_settings_over_the_table_are_told_until_put_away() {
        for over in [true, false] {
            let (keys, _, _) = told(|app| {
                let mut lobby = super::super::LobbyState::new();
                super::super::table_settings::stand_over_table(&mut lobby);
                if !over {
                    super::super::table_settings::close(&mut lobby);
                }
                app.insert_resource(lobby);
            });
            assert_eq!(keys.settings_over_table, over);
            assert!(!keys.chat && !keys.report);
        }
    }

    /// A lobby behind the table is told, and a duel of the Tower run the
    /// lobby is seated in is told as one: leaving it pauses the run.
    #[test]
    fn the_lobby_and_its_tower_duel_are_told() {
        let behind = |lobby: Option<super::super::LobbyState>| {
            told(|app| {
                if let Some(lobby) = lobby {
                    app.insert_resource(lobby);
                }
            })
            .2
        };
        assert_eq!(behind(None), Behind::default());
        let plain = super::super::LobbyState::new();
        assert_eq!(
            behind(Some(plain)),
            Behind {
                lobby: true,
                tower_run: false,
                ..Default::default()
            }
        );
        let run_id = uuid::Uuid::now_v7();
        let game_id = uuid::Uuid::now_v7();
        let mut lobby =
            super::super::LobbyState::from_settings(crate::settings::ClientSettings::default());
        lobby.echoes.seat_for_test(run_id, game_id);
        lobby
            .lobby
            .enter_challenge(baylee_client_core::lobby::SeatHandover {
                game_id: game_id.to_string(),
                seat: 0,
                seat_token: "st".into(),
                local: false,
            });
        assert_eq!(
            behind(Some(lobby)),
            Behind {
                lobby: true,
                tower_run: true,
                ..Default::default()
            }
        );
    }

    /// The Ranked theme comes up only with a live Ranked socket, and an
    /// Advent table keeps its own until then.
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn ranked_table_theme_activates_only_when_ranked_socket_is_present() {
        use crate::feltmat::{ActiveTableTheme, TableTheme};
        let mut app = App::new();
        app.init_resource::<ActiveTableTheme>()
            .init_resource::<crate::Duel>()
            .add_systems(Update, ranked_table_theme);
        app.update();
        assert_eq!(
            app.world().resource::<ActiveTableTheme>().0,
            TableTheme::Standard
        );
        app.world_mut().resource_mut::<ActiveTableTheme>().0 = TableTheme::Advent { door: 3 };
        app.update();
        assert_eq!(
            app.world().resource::<ActiveTableTheme>().0,
            TableTheme::Advent { door: 3 }
        );
        app.world_mut()
            .insert_resource(super::super::ranked::native::RankedSocket {
                generation: 1,
                look: None,
                match_id: [1; 16],
                game_id: [2; 16],
                protected: true,
                seat: 0,
                opponent_ai: None,
                format: baylee_account::ranked::Format::Standard,
                arrival_deck: None,
            });
        app.update();
        assert_eq!(
            app.world().resource::<ActiveTableTheme>().0,
            TableTheme::Ranked { tier: 11 }
        );
    }

    /// Without a social session the tray is told of no chat door, whatever
    /// the window's own state says.
    #[test]
    fn no_social_session_tells_no_chat_door() {
        let (_, news, _) = told(|app| {
            app.insert_resource(ChatUi {
                open: true,
                ..Default::default()
            });
        });
        assert!(!news.door);
        assert_eq!(news.unread, 0);
    }
}
