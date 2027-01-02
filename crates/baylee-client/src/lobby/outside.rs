//! What the lobby, the chat and the report form tell the table
//! (`crate::outside`): who holds the keyboard, and what the chat has to say
//! on the tray. Written in [`TellTheTable`], after the chat's keys have
//! opened or shut its composer for this frame.

use bevy::prelude::*;

use crate::outside::{Behind, ChatNews, OuterKeys, TellTheTable};

/// The pages of the account that hold the keys while they are up.
#[derive(bevy::ecs::system::SystemParam)]
pub(crate) struct AccountPages<'w> {
    profile: Option<Res<'w, super::ranked_profile::Page>>,
    appearance: Option<Res<'w, super::deck_appearance::Page>>,
    advent: Option<Res<'w, super::advent::Book>>,
    invites: Option<Res<'w, super::invites::Invites>>,
    manage: Option<Res<'w, super::manage::Page>>,
}

impl AccountPages<'_> {
    fn profile(&self) -> bool {
        self.profile
            .as_deref()
            .is_some_and(super::ranked_profile::Page::holds_keys)
    }

    fn others(&self) -> bool {
        if self
            .manage
            .as_deref()
            .is_some_and(super::manage::Page::holds_keys)
        {
            return true;
        }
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
    questions: Option<Res<crate::log_assistant::dialog::Held>>,
    lobby: Option<Res<super::LobbyState>>,
    entrance: Option<Res<super::entrance::Entrance>>,
    advent: Option<Res<crate::advent_duel::AdventDuel>>,
    pages: AccountPages,
    mut keys: ResMut<OuterKeys>,
    mut news: ResMut<ChatNews>,
    mut behind: ResMut<Behind>,
) {
    let (profile, account) = (pages.profile(), pages.others());
    keys.set_if_neq(OuterKeys {
        composer: chat
            .as_deref()
            .filter(|ui| {
                ui.shown()
                    && ui.typing
                    && ui.field == crate::social::Field::Composer
                    && ui.sheet.is_none()
            })
            .and_then(|_| social.as_deref()?.machine())
            .map(|m| {
                use baylee_client_core::{padmap::MessageBox, social::compose::Kind};
                match m.composer().suggestions().map(|s| s.kind) {
                    Some(Kind::Card | Kind::Player | Kind::Face) => MessageBox::Insert,
                    Some(Kind::Sticker) => MessageBox::Sticker,
                    Some(_) => MessageBox::Confirm,
                    None => MessageBox::Draft,
                }
            }),
        chat: chat
            .as_deref()
            .is_some_and(crate::social::ChatUi::has_the_caret),
        chat_buttons: chat.as_deref().is_some_and(|ui| ui.walking || ui.calling),
        report: desk
            .as_deref()
            .is_some_and(crate::report::ReportDesk::holds_keyboard)
            || questions.is_some_and(|held| held.0),
        profile,
        account: account
            || lobby
                .as_ref()
                .and_then(|state| state.quick())
                .is_some_and(|view| view.proof_open),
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
        lit: chat.is_some_and(|ui| ui.shown()),
        unread,
        urgent,
    });
    behind.set_if_neq(Behind {
        lobby: lobby.is_some(),
        tower_run: lobby.as_deref().is_some_and(super::echoes::current),
        entrance: entrance.is_some_and(|e| e.active()),
        advent_puzzle: advent
            .as_deref()
            .is_some_and(crate::advent_duel::AdventDuel::is_active),
        starter_given: advent.is_some_and(|a| a.is_active())
            || lobby.as_deref().is_some_and(|lobby| {
                super::echoes::current(lobby) || super::challenges::current(lobby)
            }),
    });
}

/// Drives the table's theme (`feltmat::ActiveTableTheme`) to
/// `TableTheme::Ranked` exclusively while a Ranked match is open, leaving
/// `Advent` and `Standard` games untouched: the highest confirmed league
/// among the seated players in the match's format, Unranked gold (11) during
/// placements.
pub(crate) fn ranked_table_theme(
    theme: Option<ResMut<crate::feltmat::ActiveTableTheme>>,
    socket: Option<Res<super::ranked::native::RankedSocket>>,
    book: Option<Res<super::ranked_profile::Book>>,
    duel: Option<Res<crate::Duel>>,
    phase: Option<Res<State<crate::DuelPhase>>>,
    watched: Option<Res<super::manage::watched::Watched>>,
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
        // An administrator who follows the match has it before them as its
        // players do.
        if let Some(seated) = watched.as_deref().and_then(|watched| watched.ranked()) {
            let ranks = seated
                .players
                .iter()
                .filter_map(|player| player.rating?.rank);
            let best = ranks
                .filter(|rank| rank.league != baylee_account::ranked::League::Unranked)
                .map(|rank| ranked_tier_index(rank.league))
                .max();
            let want = if duel.sees_as_administrator() {
                TableTheme::Ranked {
                    tier: best.unwrap_or(11),
                }
            } else {
                TableTheme::Standard
            };
            theme.set_if_neq(crate::feltmat::ActiveTableTheme(want));
        }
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

pub(super) fn ranked_table_standings(
    mut records: ResMut<super::ranked_profile::table::Records>,
    mut stands: ResMut<crate::rank_art::table::Standings>,
    (socket, played): (
        Option<Res<super::ranked::native::RankedSocket>>,
        Option<Res<super::ranked::native::PlayedTable>>,
    ),
    book: Option<Res<super::ranked_profile::Book>>,
    duel: Option<Res<crate::Duel>>,
    phase: Option<Res<State<crate::DuelPhase>>>,
    (selected, decks, watched): super::ranked_profile::table::TableTold<'_>,
) {
    use super::ranked_profile::{MatchDeck, table::Record};
    let mut next = crate::rank_art::table::Standings::default();
    let mut details = [Record::default(); 8];
    let mut captions = [("", ""); 8];
    let live = phase
        .as_deref()
        .is_none_or(|phase| *phase.get() != crate::DuelPhase::Closed);
    if let (true, Some(book), Some(duel)) = (live, book.as_deref(), duel.as_deref())
        && let Some(statics) = duel.display_statics()
    {
        // The result keeps the captions its players already had.
        let socket = socket.as_deref().or(played.as_deref().map(|p| &p.0));
        let socket = socket.filter(|s| {
            duel.replay.is_none()
                && uuid::Uuid::parse_str(&statics.game_id)
                    .is_ok_and(|id| id.into_bytes() == s.game_id)
        });
        let room = decks
            .as_deref()
            .filter(|_| duel.replay.is_none() && socket.is_none());
        let watched = watched
            .as_deref()
            .and_then(|watched| watched.ranked())
            .filter(|_| socket.is_none() && duel.sees_as_administrator());
        for seat in &statics.seats {
            let id = seat.player.get();
            let at = usize::from(id);
            if at >= details.len() {
                continue;
            }
            if let Some(player) = watched.and_then(|game| game.players.get(at)) {
                let record = Record::seated(player, book.arrival_profile(&seat.display_name));
                details[at] = record;
                next.0[at] = record.decoration();
                let deck = player.deck.as_ref();
                captions[at] = (
                    deck.and_then(|deck| deck.title.as_deref()).unwrap_or(""),
                    watched.map_or("", |game| game.format.as_str()),
                );
                continue;
            }
            let ranked = socket.map(|s| MatchDeck::read(s, id, None));
            let listed = room.and_then(|r| r.get(&statics.game_id, id));
            captions[at] = if let (Some(s), Some(deck)) = (socket, &ranked) {
                (deck.name.unwrap_or_default(), s.format.as_str())
            } else {
                listed.unwrap_or_default()
            };
            if seat.guest {
                continue;
            }
            let casual = selected
                .as_deref()
                .filter(|_| socket.is_none() && duel.replay.is_none() && !duel.watching)
                .and_then(|rating| match listed {
                    Some((name, format)) => {
                        rating.for_seat(&statics.game_id, u32::from(id), name, format)
                    }
                    None => rating.for_game(&statics.game_id, u32::from(id)),
                });
            let record = Record::read(
                book,
                socket,
                &seat.display_name,
                id,
                ranked.as_ref(),
                casual,
            );
            details[at] = record;
            next.0[at] = record.decoration();
        }
    }
    if records.0 != details {
        records.0 = details;
    }
    // Compare borrowed captions first. This mirror runs on every frame.
    for (at, (name, format)) in captions.into_iter().enumerate() {
        if records.1[at].0 != name || records.1[at].1 != format {
            records.1[at] = (name.into(), format.into());
        }
    }
    stands.set_if_neq(next);
}

/// Lends the Advent book's fetched pictures to the table's cosmetics
/// (`event_cosmetics::Art`) when the book changes, and takes them back when no
/// book stands behind the table.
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
    app.add_systems(Update, lend_the_advent_art.in_set(TellTheTable));
    app.init_resource::<crate::rank_art::table::Standings>()
        .init_resource::<super::ranked_profile::table::Records>()
        .add_systems(
            Update,
            super::ranked_profile::table::mount
                .after(crate::DuelSet::Present)
                .run_if(resource_exists::<crate::hud::UiFonts>)
                .run_if(resource_exists::<crate::settings::ClientSettings>),
        )
        .add_systems(Update, ranked_table_standings.in_set(TellTheTable));
    // Before the table draws its theme, as the duel's own systems are.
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
        let holds = |setup: fn(&mut ChatUi)| {
            told(|app| {
                app.init_resource::<ChatUi>();
                setup(&mut app.world_mut().resource_mut::<ChatUi>());
            })
            .0
            .chat
        };
        assert!(!holds(|_| {}));
        assert!(!holds(|ui| {
            ui.open = true;
            ui.drawer = true;
        }));
        assert!(holds(|ui| ui.typing = true));
        assert!(holds(|ui| ui.swallow = true));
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
                // A Tower duel says who goes first: nobody rolls for it.
                starter_given: true,
                ..Default::default()
            }
        );
    }

    /// The day's and the week's challenge deal the first turn with the task,
    /// and only at their own table.
    #[test]
    fn a_challenge_s_table_is_told_who_goes_first() {
        let starter_given = |challenge: &str| {
            let mut lobby =
                super::super::LobbyState::from_settings(crate::settings::ClientSettings::default());
            lobby.challenges.playing = Some(([7; 16], challenge.to_owned()));
            lobby
                .lobby
                .enter_challenge(baylee_client_core::lobby::SeatHandover {
                    game_id: "this-table".into(),
                    seat: 0,
                    seat_token: "st".into(),
                    local: false,
                });
            told(|app| {
                app.insert_resource(lobby);
            })
            .2
            .starter_given
        };
        assert!(starter_given("this-table"));
        assert!(!starter_given("another-table"));
    }

    fn ranked_socket() -> super::super::ranked::native::RankedSocket {
        super::super::ranked::native::RankedSocket::for_test()
    }

    #[test]
    fn seat_hover_receives_late_titles_for_both_seats_and_clears_on_the_next_game() {
        use super::super::ranked::SeatDeck;
        use super::super::ranked::native::{PlayedTable, RankedSocket};
        use super::super::ranked_profile::{Book, table::Records};
        use crate::rank_art::table::Standings;
        use baylee_client_core::test_support::statics;
        use baylee_core::ids::PlayerId;
        use bevy::ecs::system::RunSystemOnce;

        let titled = |socket: RankedSocket| RankedSocket {
            decks: ["Fjord", "Ridge"].map(|title| {
                Some(SeatDeck {
                    title: Some(title.into()),
                    standing: None,
                })
            }),
            ..socket
        };
        let socket = ranked_socket();
        let mut table = statics(0);
        table.game_id = uuid::Uuid::from_bytes(socket.game_id).to_string();
        let mut away = table.seats[0].clone();
        away.player = PlayerId::new(1);
        away.display_name = "Rhea#0042".into();
        table.seats.insert(0, away);
        let mut app = App::new();
        app.init_resource::<crate::Duel>()
            .init_resource::<super::super::LobbyState>()
            .init_resource::<Book>()
            .init_resource::<Standings>()
            .init_resource::<Records>()
            .add_systems(Update, ranked_table_standings);
        app.world_mut().resource_mut::<crate::Duel>().statics = Some(table);
        app.update();
        assert!(app.world().resource::<Records>().1[1].0.is_empty());
        app.insert_resource(titled(socket));
        app.update();
        let records = app.world().resource::<Records>();
        assert_eq!(records.1[0].0, "Fjord");
        assert_eq!(records.1[1].0, "Ridge");
        assert_eq!(records.1[1].1, "standard");
        // The game ends and its transport goes; the result still stands.
        let captions = records.1.clone();
        app.world_mut()
            .run_system_once(super::super::ranked::native::close_game_transport)
            .unwrap();
        assert!(!app.world().contains_resource::<RankedSocket>());
        app.update();
        assert_eq!(app.world().resource::<Records>().1, captions);
        app.world_mut()
            .run_system_once(super::super::ranked::native::clear_game_marker)
            .unwrap();
        assert!(!app.world().contains_resource::<PlayedTable>());
        app.update();
        let records = app.world().resource::<Records>();
        assert!(records.1.iter().all(|(name, _)| name.is_empty()));
        app.insert_resource(titled(ranked_socket()));
        app.world_mut().resource_mut::<crate::Duel>().statics = Some(statics(0));
        app.update();
        let records = app.world().resource::<Records>();
        assert!(
            records
                .1
                .iter()
                .all(|(name, format)| name.is_empty() && format.is_empty())
        );
    }

    /// The Ranked theme comes up only with a live Ranked socket, and an
    /// Advent table keeps its own until then.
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
        app.world_mut().insert_resource(ranked_socket());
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
            app.init_resource::<ChatUi>();
            app.world_mut().resource_mut::<ChatUi>().open = true;
        });
        assert!(!news.door);
        assert_eq!(news.unread, 0);
    }
}
