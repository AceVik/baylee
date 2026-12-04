//! Real Bevy controls for account-global tasks, independent of gateway admission.
#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_client_core::challenges::{Action, api};
use bevy::ecs::system::RunSystemOnce;
mod focus;
mod tower;

fn screen(lang: Lang) -> (App, std::sync::mpsc::Receiver<central::Job>) {
    let mut app = headless();
    let (handle, jobs) = central::Handle::queued_for_test();
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        central::restored_for_test(&mut state, Vec::new());
        state.central.as_mut().unwrap().handle = Some(handle);
        state.lobby.set_lang(lang);
        // A deep-linked detail remains account-global; lobby tile entry is
        // exercised separately with an admitted gateway below.
        state.hub = Hub::Challenges;
        state.ensure_central_lobby(&Mailbox::default());
    }
    // These tests count the challenge's own jobs; the calendar's sign-in ask
    // is not one of them.
    crate::lobby::advent::answered_for_test(&mut app);
    app.update();
    settle(&mut app);
    let id = *uuid::Uuid::now_v7().as_bytes();
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        let model = &mut state.challenges.model;
        model.busy = false;
        model.loaded = true;
        model.now = 1_794_182_401;
        model.selected = Some(id);
        model.detail = Some(api::Challenge {
            id,
            digest: [1; 32],
            withdrawn: false,
            description: api::Description {
                period: api::Period::containing(api::Kind::Daily, model.now).unwrap(),
                title: api::Words {
                    en: "Crossroads".into(),
                    de: "Weggabelung".into(),
                },
                instructions: api::Words {
                    en: "Win this game".into(),
                    de: "Gewinne dieses Spiel".into(),
                },
                deck: "4 Lightning Bolt".into(),
                executor: "test".into(),
                target_turn: 1,
                expected_minutes: 10,
            },
        });
        model.personal = Some(api::TaskProgress {
            challenge: id,
            starts: 0,
            failures: 0,
            hint_level: 0,
            listed: false,
            first_win: None,
            completed_at: None,
            live_week: None,
            tactician: false,
            first_try: false,
            best_turn: None,
        });
    }
    settle(&mut app);
    (app, jobs)
}

/// Tower Echoes is not live for the open beta (owner, 27.11.2026): until
/// Central is found to delegate a Tower, its tile is not drawn and nothing in
/// the lobby opens onto an error; once Central answers that one is there,
/// the tile stands beside Ranked.
#[test]
fn without_a_tower_at_central_its_tile_is_not_drawn() {
    let (mut app, _jobs) = screen(Lang::En);
    stocked(&mut app);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.gateway_selected = true;
        state.lobby.apply(LobbyEvent::Games(GameListing::default()));
    }
    press(
        &mut app,
        crate::lobby::header::nav_press(crate::lobby::header::NavTab::Play),
    );
    settle(&mut app);
    let open = Press::Echoes(crate::lobby::echoes::Action::Open);
    assert!(!presses(&mut app).contains(&open));
    assert!(
        !labels(&mut app).contains(&Phrase::TowerRunTitle.text(Lang::En).to_string()),
        "no Tower tile before Central says there is a Tower"
    );
    app.world_mut()
        .resource_mut::<LobbyState>()
        .echoes
        .tower_answered(true);
    settle(&mut app);
    assert!(presses(&mut app).contains(&open), "answered, it stands");
}

#[test]
fn gateway_lobby_exposes_three_activities_beside_the_table_controls() {
    let (mut app, _jobs) = screen(Lang::De);
    stocked(&mut app);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        let task = state.challenges.model.detail.clone().unwrap();
        let mut weekly = task.clone();
        weekly.id = *uuid::Uuid::now_v7().as_bytes();
        weekly.description.period =
            api::Period::containing(api::Kind::Weekly, state.challenges.model.now).unwrap();
        state.challenges.model.catalogue = vec![task, weekly];
        state.gateway_selected = true;
        state.echoes.tower_answered(true);
        state.lobby.apply(LobbyEvent::Games(GameListing::default()));
    }
    press(
        &mut app,
        crate::lobby::header::nav_press(crate::lobby::header::NavTab::Play),
    );
    settle(&mut app);
    let found = presses(&mut app);
    assert!(found.contains(&Press::Play(PlayPress::CreateTable)));
    assert!(found.contains(&Press::Echoes(crate::lobby::echoes::Action::Open)));
    assert_eq!(
        found
            .iter()
            .filter(|p| matches!(p, Press::Challenges(Action::Select(_))))
            .count(),
        2
    );
    let words = labels(&mut app);
    for title in [
        Phrase::TowerRunTitle,
        Phrase::ChallengeDaily,
        Phrase::ChallengeWeekly,
        Phrase::Tables,
    ] {
        assert!(
            words.contains(&title.text(Lang::De).to_string()),
            "{words:?}"
        );
    }
    assert!(!words.contains(&Phrase::ChallengeNav.text(Lang::De).to_string()));
    assert!(!app.world().resource::<LobbyState>().showing_gateway_hub());
    let before = app.world().resource::<UiRebuilds>().total;
    app.update();
    app.update();
    assert_eq!(app.world().resource::<UiRebuilds>().total, before);
    let daily = app
        .world()
        .resource::<LobbyState>()
        .challenges
        .model
        .catalogue[0]
        .id;
    tap_control(&mut app, "daily activity", |p| {
        *p == Press::Challenges(Action::Select(daily))
    });
    settle(&mut app);
    assert_eq!(app.world().resource::<LobbyState>().hub, Hub::Challenges);
}

/// Central's sign-in lands on the Gateways tab, and entering a gateway keeps
/// it there while the hub draws the Play screen with its Daily and Weekly
/// tiles. They read the calendar there as on the Play tab, instead of saying
/// "loading" until the player happens to visit the Challenges page.
#[test]
fn the_play_screen_entered_from_the_gateway_list_reads_the_calendar() {
    let mut app = headless();
    let (handle, jobs) = central::Handle::queued_for_test();
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        central::restored_for_test(&mut state, Vec::new());
        state.central.as_mut().unwrap().handle = Some(handle);
        state.hub = Hub::Gateways;
        state.gateway_selected = true;
        state.lobby.apply(LobbyEvent::LoggedIn {
            token: "a session".into(),
            username: Some("Laurel".into()),
        });
    }
    settle(&mut app);
    app.update();
    let state = app.world().resource::<LobbyState>();
    assert_eq!(state.hub, Hub::Gateways);
    assert!(state.showing_play(), "the hub draws the Play screen here");
    assert!(
        state.challenges.model.busy,
        "the tiles asked for the calendar"
    );
    assert!(jobs.try_recv().is_ok(), "the account's worker got the read");
}

#[test]
fn challenges_work_before_selecting_a_gate_and_default_to_private_scores() {
    for lang in [Lang::En, Lang::De] {
        let (mut app, _jobs) = screen(lang);
        let state = app.world().resource::<LobbyState>();
        assert!(!state.gateway_selected);
        assert_eq!(state.hub, Hub::Challenges);
        assert!(!state.challenges.model.listed);
        let found = presses(&mut app);
        for action in [
            Action::Play,
            Action::Hint,
            Action::Deck,
            Action::Board(api::Board::FirstWin),
            Action::Board(api::Board::BestTurns),
            Action::Board(api::Board::Sprint),
        ] {
            assert!(found.contains(&Press::Challenges(action)), "{found:?}");
        }
        assert!(labels(&mut app).contains(&Phrase::ChallengePrivate.text(lang).to_string()));
        let before = app.world().resource::<UiRebuilds>().total;
        for _ in 0..4 {
            app.update();
        }
        assert_eq!(
            app.world().resource::<UiRebuilds>().total,
            before,
            "idle challenge frames must retain their nodes"
        );
    }
}

#[test]
fn challenge_pages_scroll_over_empty_space_and_keep_the_offset_on_refresh() {
    let (mut app, _jobs) = screen(Lang::De);
    app.world_mut()
        .resource_mut::<LobbyState>()
        .challenges
        .model
        .badges = api::BadgeKind::ALL
        .into_iter()
        .map(|kind| kind.progress(0))
        .collect();
    for detailed in [true, false] {
        let id = app
            .world()
            .resource::<LobbyState>()
            .challenges
            .model
            .detail
            .as_ref()
            .unwrap()
            .id;
        app.world_mut()
            .resource_mut::<LobbyState>()
            .challenges
            .model
            .selected = detailed.then_some(id);
        app.world_mut().resource_mut::<LobbyState>().hub = Hub::Challenges;
        settle(&mut app);
        let body = app
            .world_mut()
            .query::<(Entity, &Scrollable)>()
            .iter(app.world())
            .find(|(_, list)| list.0 == List::Table)
            .unwrap()
            .0;
        assert!(
            app.world()
                .get::<Pickable>(body)
                .is_none_or(|p| p.is_hoverable),
            "empty space must receive pointer scrolling"
        );
        app.world_mut().entity_mut(body).insert((
            ScrollPosition(Vec2::ZERO),
            ComputedNode {
                size: Vec2::new(1200.0, 400.0),
                content_size: Vec2::new(1200.0, 1600.0),
                ..default()
            },
        ));
        app.world_mut()
            .resource_mut::<Messages<PointerScroll>>()
            .write(aimed(
                body,
                crate::test_pointer::Scroll {
                    unit: MouseScrollUnit::Pixel,
                    x: 0.0,
                    y: -120.0,
                    hit: bevy::picking::backend::HitData::new(Entity::PLACEHOLDER, 0.0, None, None),
                    phase: bevy::input::touch::TouchPhase::Moved,
                },
            ));
        app.update();
        assert!((app.world().get::<ScrollPosition>(body).unwrap().y - 120.0).abs() < 0.01);
        let action = if detailed {
            Action::Rules
        } else {
            Action::Badge(api::BadgeKind::Daily)
        };
        press(&mut app, Press::Challenges(action));
        settle(&mut app);
        let offset = app
            .world_mut()
            .query::<(&Scrollable, &ScrollPosition)>()
            .iter(app.world())
            .find(|(list, _)| list.0 == List::Table)
            .unwrap()
            .1
            .y;
        assert!(
            (offset - 120.0).abs() < 0.01,
            "reward expansion reset the scroll"
        );
    }
}

/// The task's page is organised, not a run of small lines: its groups are
/// named, its long reads stay folded, and the rankings are one table whose
/// columns are named once.
#[test]
fn a_task_page_names_its_groups_and_ranks_in_one_table() {
    for lang in [Lang::En, Lang::De] {
        let (mut app, _jobs) = screen(lang);
        let said = labels(&mut app);
        for caption in [
            Phrase::ChallengeSectionProgress,
            Phrase::ChallengeStatRank,
            Phrase::ChallengeStatPlayer,
            Phrase::ChallengeStatTurns,
            Phrase::ChallengeStatFailures,
            Phrase::ChallengeStatTime,
        ] {
            let caption = caption.text(lang).to_uppercase();
            assert_eq!(
                said.iter().filter(|line| **line == caption).count(),
                1,
                "{caption} names one group or column: {said:?}"
            );
        }
        // What the task asks stands as tiles, each named once; the listing
        // is one line with its switch, and the consent beside it.
        for shown in [
            Phrase::ChallengeFactGoal,
            Phrase::ChallengeFactTime,
            Phrase::ChallengePrivate,
            Phrase::ChallengeConsent,
            Phrase::ChallengeNotCompleted,
            Phrase::ChallengeNoScores,
        ] {
            let shown = shown.text(lang).to_string();
            assert_eq!(
                said.iter().filter(|line| **line == shown).count(),
                1,
                "{shown}: {said:?}"
            );
        }
        assert!(
            said.contains(&Phrase::ChallengeFactTurn.fill(lang, &["1"])),
            "{said:?}"
        );
        for folded in [Phrase::ChallengeRules, Phrase::ChallengeBadgeRules] {
            assert!(!said.contains(&folded.text(lang).to_string()), "{said:?}");
        }
        assert!(!said.contains(&"4 Lightning Bolt".to_string()), "{said:?}");
    }
}

#[test]
fn hint_confirmation_blocks_other_actions_and_cancel_never_reveals_a_hint() {
    let (mut app, _jobs) = screen(Lang::De);
    press(&mut app, Press::Challenges(Action::Hint));
    app.update();
    let found = presses(&mut app);
    assert!(found.contains(&Press::Challenges(Action::Confirm)));
    assert!(found.contains(&Press::Challenges(Action::Cancel)));
    assert!(!found.contains(&Press::Challenges(Action::Play)));
    assert!(labels(&mut app).contains(&Phrase::ChallengeHintConfirm.text(Lang::De).to_string()));
    press(&mut app, Press::Challenges(Action::Cancel));
    app.update();
    assert!(
        app.world()
            .resource::<LobbyState>()
            .challenges
            .model
            .hint
            .is_none()
    );
    assert_eq!(
        app.world()
            .resource::<LobbyState>()
            .challenges
            .model
            .personal
            .as_ref()
            .unwrap()
            .hint_level,
        0
    );
}

#[test]
fn changing_central_account_clears_all_private_challenge_state() {
    let (mut app, _jobs) = screen(Lang::En);
    let (handle, _new_jobs) = central::Handle::queued_for_test();
    app.world_mut()
        .resource_mut::<LobbyState>()
        .central
        .as_mut()
        .unwrap()
        .handle = Some(handle);
    app.update();
    let state = app.world().resource::<LobbyState>();
    assert!(state.challenges.model.personal.is_none());
    assert!(state.challenges.model.selected.is_none());
    assert!(state.challenges.model.active.is_empty());
}

#[test]
fn website_challenge_links_wait_for_refresh_and_confirmation_before_being_consumed() {
    use crate::links::Arrived;
    use baylee_client_core::{challenges::Confirmation, deeplink::Link};
    for confirming in [false, true] {
        let mut app = App::new();
        let (handle, _jobs) = central::Handle::queued_for_test();
        let mut state = LobbyState::from_settings(crate::settings::ClientSettings::default());
        central::restored_for_test(&mut state, vec![]);
        state.central.as_mut().unwrap().handle = Some(handle);
        crate::lobby::challenges::ask(&mut state, Action::Refresh);
        state.challenges.model.busy = !confirming;
        state.challenges.model.confirmation = confirming.then_some(Confirmation::Hint(1));
        let id = *uuid::Uuid::now_v7().as_bytes();
        app.insert_resource(state)
            .init_resource::<Mailbox>()
            .init_resource::<Arrived>()
            .add_systems(Update, crate::lobby::links::follow);
        app.world_mut().resource_mut::<Arrived>().link = Some(Link::Challenge(id));
        app.update();
        assert_eq!(
            app.world().resource::<Arrived>().link,
            Some(Link::Challenge(id))
        );
        assert!(
            app.world()
                .resource::<LobbyState>()
                .challenges
                .model
                .selected
                .is_none()
        );
        {
            let mut state = app.world_mut().resource_mut::<LobbyState>();
            state.challenges.model.busy = false;
            state.challenges.model.confirmation = None;
        }
        app.update();
        assert!(app.world().resource::<Arrived>().link.is_none());
        assert_eq!(
            app.world()
                .resource::<LobbyState>()
                .challenges
                .model
                .selected,
            Some(id)
        );
    }
}

#[test]
fn keyboard_walks_challenge_actions_and_confirms_or_cancels_without_a_pointer() {
    use crate::shellkit::focus::{Stop, TabTables};
    let (mut app, _jobs) = screen(Lang::En);
    front_keys::clears_a_despawned_focus(&mut app);
    let controls: Vec<_> = app
        .world_mut()
        .query::<(&Press, Option<&Stop>)>()
        .iter(app.world())
        .filter_map(|(press, stop)| {
            matches!(press, Press::Challenges(_)).then_some((*press, stop.copied()))
        })
        .collect();
    for (press, stop) in controls {
        let stop = stop.unwrap_or_else(|| panic!("unreachable control {press:?}"));
        let tables = app.world().resource::<TabTables>();
        assert!(tables.table(stop.table).unwrap().stops.contains(&stop.id));
    }
    for _ in 0..20 {
        if front_keys::focused_id(&app) == Some("hint") {
            break;
        }
        front_keys::tab(&mut app, false);
    }
    assert_eq!(front_keys::focused_id(&app), Some("hint"));
    front_keys::press_key(&mut app, KeyCode::Enter, Key::Enter, &[]);
    assert!(
        app.world()
            .resource::<LobbyState>()
            .challenges
            .model
            .confirmation
            .is_some()
    );
    assert_eq!(
        front_keys::focused(&app),
        Some(Stop::new("challenge-confirm", "cancel"))
    );
    front_keys::tab(&mut app, false);
    assert_eq!(front_keys::focused_id(&app), Some("confirm"));
    front_keys::tab(&mut app, false);
    assert_eq!(
        front_keys::focused_id(&app),
        Some("cancel"),
        "the confirmation traps Tab"
    );
    front_keys::press_key(&mut app, KeyCode::Space, Key::Space, &[]);
    assert!(
        app.world()
            .resource::<LobbyState>()
            .challenges
            .model
            .confirmation
            .is_none()
    );
    assert!(
        app.world()
            .resource::<LobbyState>()
            .challenges
            .model
            .hint
            .is_none()
    );
}

#[test]
fn ordinary_seat_response_restores_challenge_context_but_stale_replies_cannot() {
    let (mut app, _jobs) = screen(Lang::En);
    let task = *uuid::Uuid::now_v7().as_bytes();
    let response = answer(
        200,
        &serde_json::json!({
            "game_id": "resumed-challenge", "seat": 0, "seat_token": "synthetic",
            "challenge": task,
        })
        .to_string(),
    );
    let event = crate::lobby::http::decode(Lang::En, Expect::Seat, &response);
    assert!(matches!(event, LobbyEvent::ChallengeSeated { challenge, .. } if challenge == task));
    let epoch = app.world().resource::<LobbyState>().gateway_epoch;
    // This test covers the accepted HTTP reply; the real socket is covered by
    // the gateway integration. Do not open a network host from this headless app.
    app.world_mut().resource_mut::<LobbyState>().connected = true;
    let mailbox = app.world().resource::<Mailbox>().clone();
    mailbox.0.lock().unwrap().push(Reply::Remote(
        epoch.wrapping_add(1),
        Box::new(Reply::Event(event.clone())),
    ));
    app.update();
    assert!(!crate::lobby::challenges::current(
        app.world().resource::<LobbyState>()
    ));
    mailbox
        .0
        .lock()
        .unwrap()
        .push(Reply::Remote(epoch, Box::new(Reply::Event(event))));
    app.update();
    assert!(crate::lobby::challenges::current(
        app.world().resource::<LobbyState>()
    ));
    // The end screen takes the same predicate, and return selects this exact task.
    app.world_mut()
        .run_system_once(crate::lobby::challenges::returned)
        .unwrap();
    let state = app.world().resource::<LobbyState>();
    assert_eq!(state.hub, Hub::Challenges);
    assert_eq!(state.challenges.model.selected, Some(task));
    assert!(state.challenges.model.busy, "the result refresh was queued");
}

#[test]
fn tower_context_survives_seat_discovery_only_after_the_gateway_epoch_check() {
    let (mut app, _jobs) = screen(Lang::En);
    let run = *uuid::Uuid::now_v7().as_bytes();
    let response = answer(
        200,
        &serde_json::json!({
            "game_id": uuid::Uuid::now_v7().to_string(), "seat": 0,
            "seat_token": "synthetic-only", "tower": run,
        })
        .to_string(),
    );
    let event = crate::lobby::http::decode(Lang::En, Expect::Seat, &response);
    assert!(matches!(event, LobbyEvent::TowerSeated { run: id, .. } if id == run));
    let epoch = app.world().resource::<LobbyState>().gateway_epoch;
    app.world_mut().resource_mut::<LobbyState>().connected = true;
    let mailbox = app.world().resource::<Mailbox>().clone();
    mailbox.0.lock().unwrap().push(Reply::Remote(
        epoch.wrapping_add(1),
        Box::new(Reply::Event(event.clone())),
    ));
    app.update();
    assert!(!crate::lobby::echoes::current(
        app.world().resource::<LobbyState>()
    ));
    mailbox
        .0
        .lock()
        .unwrap()
        .push(Reply::Remote(epoch, Box::new(Reply::Event(event))));
    app.update();
    assert!(crate::lobby::echoes::current(
        app.world().resource::<LobbyState>()
    ));
    assert!(!crate::lobby::challenges::current(
        app.world().resource::<LobbyState>()
    ));
    app.world_mut()
        .run_system_once(crate::lobby::echoes::native::returned)
        .unwrap();
    let state = app.world().resource::<LobbyState>();
    assert_eq!(state.hub, Hub::Challenges);
    assert!(state.echoes.opened);
}

#[test]
fn silent_refresh_keeps_loaded_tiles_and_back_alive() {
    let (mut app, jobs) = screen(Lang::En);
    stocked(&mut app);
    while jobs.try_recv().is_ok() {}
    let daily = {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        let task = state.challenges.model.detail.clone().unwrap();
        let mut weekly = task.clone();
        weekly.id = *uuid::Uuid::now_v7().as_bytes();
        weekly.description.period =
            api::Period::containing(api::Kind::Weekly, state.challenges.model.now).unwrap();
        let id = task.id;
        state.challenges.model.catalogue = vec![task, weekly];
        state.gateway_selected = true;
        state.lobby.apply(LobbyEvent::Games(GameListing::default()));
        crate::lobby::challenges::ask(&mut state, Action::Refresh);
        assert!(state.challenges.model.busy && !state.challenges.model.blocking());
        id
    };
    settle(&mut app);
    assert!(
        presses(&mut app).contains(&Press::Challenges(Action::Back)),
        "Back stays live during a background refresh of a loaded task"
    );
    press(
        &mut app,
        crate::lobby::header::nav_press(crate::lobby::header::NavTab::Play),
    );
    settle(&mut app);
    let play_presses = presses(&mut app);
    assert_eq!(
        play_presses
            .iter()
            .filter(|p| matches!(p, Press::Challenges(Action::Select(_))))
            .count(),
        2,
        "loaded Daily and Weekly tiles stay live during a silent refresh"
    );
    tap_control(&mut app, "daily during silent refresh", |p| {
        *p == Press::Challenges(Action::Select(daily))
    });
    settle(&mut app);
    let state = app.world().resource::<LobbyState>();
    assert_eq!(state.hub, Hub::Challenges);
    assert_eq!(state.challenges.model.selected, Some(daily));
    assert!(
        state.challenges.model.blocking(),
        "opening a task supersedes the background refresh with a blocking load"
    );
    assert!(
        !presses(&mut app).contains(&Press::Challenges(Action::Back)),
        "blocking actions still disable controls until they settle"
    );
}

#[test]
fn escape_in_tower_dismisses_spare_cards_then_returns_to_play_like_back() {
    use super::front_keys::press_key;

    let (mut app, _jobs) = screen(Lang::En);
    stocked(&mut app);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.gateway_selected = true;
        state.echoes.tower_answered(true);
        state.lobby.apply(LobbyEvent::Games(GameListing::default()));
        state.hub = Hub::Challenges;
        state.echoes.opened = true;
        state.echoes.spare_cards_open = true;
    }
    settle(&mut app);

    // First Escape closes the inline spare-cards drawer and stays in the Tower.
    press_key(&mut app, KeyCode::Escape, Key::Escape, &[]);
    {
        let state = app.world().resource::<LobbyState>();
        assert!(!state.echoes.spare_cards_open);
        assert!(state.echoes.opened);
        assert_eq!(state.hub, Hub::Challenges);
    }

    // Second Escape closes the Tower and lands on Lobby Play, matching Back.
    press_key(&mut app, KeyCode::Escape, Key::Escape, &[]);
    {
        let state = app.world().resource::<LobbyState>();
        assert!(!state.echoes.opened);
        assert_eq!(state.hub, Hub::Play);
    }
}

#[test]
#[allow(clippy::too_many_lines)]
fn folded_daily_and_weekly_briefings_fit_without_scrollbar_at_default_desktop() {
    use crate::shellkit::{ShellMetrics, TextSize, Viewport, controls::Kit, px_fixed};
    use bevy::ui_widgets::Scrollbar;

    for (kind, instructions_en, instructions_de) in [
        (
            api::Kind::Daily,
            "Win this game as fast as you can using the supplied red-green burn deck.",
            "Gewinne dieses Spiel so schnell wie möglich mit dem vorgegebenen Rot-Grün-Deck.",
        ),
        (
            api::Kind::Weekly,
            "Outlast a patient opponent across a longer game. Manage your resources carefully across multiple turns, hold back removal for key threats, and close the match cleanly without losing tempo or running out of answers.",
            "Bestehe gegen einen geduldigen Gegner über ein längeres Spiel. Teile deine Ressourcen über mehrere Züge sorgfältig ein, halte Antworten für wichtige Bedrohungen bereit und schließe die Partie sauber ab.",
        ),
    ] {
        for lang in [Lang::En, Lang::De] {
            let (mut app, fonts) = crate::face::testing::layout_app();
            app.add_systems(Update, crate::lobby::scrollbars::show_when_needed);
            let mut state = LobbyState::default();
            central::restored_for_test(&mut state, Vec::new());
            state.lobby.set_lang(lang);
            assert!(
                state.can_enter_challenges(),
                "test exercises the full challenge detail page"
            );
            let id = [7; 16];
            let now = i64::try_from(crate::lobby::parts::now_secs()).unwrap_or(1_794_182_401);
            let model = &mut state.challenges.model;
            model.busy = false;
            model.loaded = true;
            model.now = now;
            model.selected = Some(id);
            model.detail = Some(api::Challenge {
                id,
                digest: [1; 32],
                withdrawn: false,
                description: api::Description {
                    period: api::Period::containing(kind, model.now).unwrap(),
                    title: api::Words {
                        en: "The long game".into(),
                        de: "Das lange Spiel".into(),
                    },
                    instructions: api::Words {
                        en: instructions_en.into(),
                        de: instructions_de.into(),
                    },
                    deck: "[deck:Crossroads]\n24 Mountain\n16 Forest\n4 Lightning Bolt".into(),
                    executor: "test".into(),
                    target_turn: 6,
                    expected_minutes: 15,
                },
            });
            model.personal = Some(api::TaskProgress {
                challenge: id,
                starts: 0,
                failures: 0,
                hint_level: 0,
                listed: false,
                first_win: None,
                completed_at: None,
                live_week: None,
                tactician: false,
                first_try: false,
                best_turn: None,
            });
            let kit = Kit {
                fonts: &fonts,
                m: ShellMetrics::of(Viewport::desktop(1728.0, 1052.0), TextSize::M),
                german: lang == Lang::De,
            };
            let scrolled = Scrolled::default();
            let mut commands = app.world_mut().commands();
            let root = commands
                .spawn(Node {
                    width: px_fixed(1728.0),
                    height: px_fixed(1052.0 - kit.m.header),
                    flex_direction: FlexDirection::Column,
                    ..default()
                })
                .id();
            crate::lobby::challenges::draw::draw(
                &mut commands,
                root,
                &state,
                Metrics::of(1728.0),
                kit,
                &scrolled,
            );
            app.world_mut().flush();
            for _ in 0..5 {
                app.update();
            }
            let world = app.world_mut();
            let (scroller, computed) = world
                .query::<(Entity, &Scrollable, &ComputedNode)>()
                .iter(world)
                .find(|(_, scrollable, _)| scrollable.0 == List::Table)
                .map(|(e, _, c)| (e, *c))
                .expect("challenge detail scroller");
            assert!(
                computed.content_size.y <= computed.size.y + 0.5,
                "{kind:?} {lang:?}: folded briefing overflows default 1728x1052 viewport ({:.1} > {:.1})",
                computed.content_size.y,
                computed.size.y
            );
            // The bar's room is held either way, on both sides, so the page
            // stands centred and still whether it runs over or not; a page
            // that fits shows no bar in it.
            let (bar_display, bar_shown) = world
                .query_filtered::<(&Scrollbar, &Node, &Visibility), With<crate::lobby::scrollbars::OnlyWhenNeeded>>()
                .iter(world)
                .find(|(bar, ..)| bar.target == scroller)
                .map(|(_, node, shown)| (node.display, *shown))
                .expect("challenge detail scrollbar");
            assert_eq!(
                (bar_display, bar_shown),
                (Display::Flex, Visibility::Hidden),
                "{kind:?} {lang:?}: folded briefing must hide its scrollbar when it fits"
            );
        }
    }
}

fn ranked(rank: u32) -> api::Standing {
    api::Standing {
        rank,
        name: format!("Player {rank}"),
        tag: Some(rank),
        own: false,
        failures: 0,
        turn: 5,
        milliseconds: None,
    }
}

fn rebuilds(app: &App) -> u64 {
    app.world().resource::<UiRebuilds>().total
}

/// A wait keeps the page's controls as they look and only refuses their
/// press; once it has grown long they are drawn off and say why. Greyed for
/// the blink an answer takes, every button of the page went out and came
/// back at every press (owner, 04.12.2026).
#[test]
fn a_short_wait_refuses_presses_without_greying_and_a_long_one_says_why() {
    let (mut app, _jobs) = screen(Lang::En);
    // Sixty frames a second, whatever the machine running the test.
    app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
        std::time::Duration::from_micros(16_667),
    ));
    let tips = |app: &mut App| {
        let mut query = app
            .world_mut()
            .query::<&crate::shellkit::controls::Tooltip>();
        query.iter(app.world()).count()
    };
    let drawn = |app: &mut App| {
        let mut query = app.world_mut().query::<&Press>();
        query.iter(app.world()).copied().collect::<Vec<_>>()
    };
    app.update();
    let waits = [
        Press::Challenges(Action::Back),
        Press::Challenges(Action::Play),
        Press::Challenges(Action::Visibility),
        Press::Challenges(Action::Board(api::Board::FirstWin)),
    ];
    let live = presses(&mut app);
    for press in waits {
        assert!(live.contains(&press), "{press:?} at rest: {live:?}");
    }
    let at_rest = tips(&mut app);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        crate::lobby::challenges::ask(&mut state, Action::Board(api::Board::BestTurns));
        assert!(state.challenges.model.blocking());
    }
    settle(&mut app);
    app.update();
    let (live, all) = (presses(&mut app), drawn(&mut app));
    for press in waits {
        assert!(!live.contains(&press), "{press:?} answers while waiting");
        assert!(all.contains(&press), "{press:?} is still drawn");
    }
    assert!(!app.world().resource::<LobbyState>().challenges.model.slow);
    assert_eq!(tips(&mut app), at_rest, "no control is drawn off yet");

    // The answer is still out six tenths of a second on.
    for _ in 0..45 {
        app.update();
    }
    assert!(app.world().resource::<LobbyState>().challenges.model.slow);
    assert!(
        tips(&mut app) > at_rest,
        "a long wait is said on the controls it holds"
    );
    let live = presses(&mut app);
    for press in waits {
        assert!(!live.contains(&press), "{press:?} answers while waiting");
    }
}

/// The minute's re-read of a task's page that stands is taken in unseen:
/// the page is drawn again only when what it shows has changed. Before, the
/// whole tree was torn down and built again twice a minute to show the same
/// scores.
#[test]
fn a_reread_of_a_standing_task_page_rebuilds_only_for_news() {
    let (mut app, _jobs) = screen(Lang::En);
    let reread = |app: &mut App, standings: Vec<api::Standing>| {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        let state = state.bypass_change_detection();
        state.challenges.model.busy = false;
        let work = state
            .challenges
            .model
            .act(Action::Refresh, *uuid::Uuid::now_v7().as_bytes())
            .expect("a re-read");
        assert!(state.challenges.model.rereading());
        let model = &state.challenges.model;
        let answers = vec![
            api::Response::Detail {
                now: model.now + 60,
                challenge: model.detail.clone().unwrap(),
                standings,
            },
            api::Response::Personal {
                progress: model.personal.clone().unwrap(),
            },
        ];
        crate::lobby::challenges::answer_for_test(state, work, answers);
    };
    for _ in 0..3 {
        app.update();
    }
    let before = rebuilds(&app);
    reread(&mut app, Vec::new());
    for _ in 0..3 {
        app.update();
    }
    assert!(
        !app.world()
            .resource::<LobbyState>()
            .challenges
            .model
            .rereading(),
        "the answer was taken in"
    );
    assert_eq!(rebuilds(&app), before, "the same page is not drawn again");

    reread(&mut app, vec![ranked(1)]);
    for _ in 0..3 {
        app.update();
    }
    assert_eq!(rebuilds(&app), before + 1, "a new row is drawn, once");
    assert!(
        labels(&mut app)
            .iter()
            .any(|line| line.contains("Player 1")),
        "{:?}",
        labels(&mut app)
    );
}

/// A task's page stands whole while its answer is on its way: the progress
/// cells hold their places with a dash and the rankings with a skeleton, so
/// the answer fills the page in and moves nothing. Before, the page showed
/// its masthead alone and was then drawn a second time.
#[test]
fn a_task_page_holds_its_places_until_the_answer() {
    for lang in [Lang::En, Lang::De] {
        let (mut app, _jobs) = screen(lang);
        let places = [
            Phrase::ChallengeSectionProgress.text(lang).to_uppercase(),
            Phrase::ChallengeStatStarts.text(lang).to_string(),
            Phrase::ChallengeStatBest.text(lang).to_string(),
            Phrase::ChallengeFactGoal.text(lang).to_string(),
            Phrase::ChallengePrivate.text(lang).to_string(),
            Phrase::ChallengeStatRank.text(lang).to_uppercase(),
        ];
        let answered = labels(&mut app);
        {
            let mut state = app.world_mut().resource_mut::<LobbyState>();
            let model = &mut state.challenges.model;
            model.personal = None;
            model.busy = true;
            assert!(model.awaiting_personal());
        }
        settle(&mut app);
        let waiting = labels(&mut app);
        for place in &places {
            assert!(answered.contains(place), "{place}: {answered:?}");
            assert!(
                waiting.contains(place),
                "{place} while waiting: {waiting:?}"
            );
        }
        assert!(
            waiting.contains(&"Weggabelung".to_string())
                || waiting.contains(&"Crossroads".to_string()),
            "the task is named at once: {waiting:?}"
        );
        for unknown in [Phrase::ChallengeNoScores, Phrase::ChallengeNotCompleted] {
            assert!(
                !waiting.contains(&unknown.text(lang).to_string()),
                "nothing is claimed before the answer: {waiting:?}"
            );
        }
        let all: Vec<Press> = {
            let mut query = app.world_mut().query::<&Press>();
            query.iter(app.world()).copied().collect()
        };
        for press in [Action::Play, Action::Hint, Action::Visibility] {
            assert!(
                all.contains(&Press::Challenges(press)),
                "{press:?} holds its place: {all:?}"
            );
        }
    }
}

/// The rankings scroll in a room of their own, so a board with thirty rows
/// and one with none leave the page as tall; another board keeps the rows
/// that stand until its own arrive, and the pager says which places show.
#[test]
fn the_rankings_keep_their_room_and_their_rows_under_another_board() {
    let (mut app, _jobs) = screen(Lang::En);
    let listed = |app: &mut App| {
        let mut query = app.world_mut().query::<&Scrollable>();
        query
            .iter(app.world())
            .filter(|list| list.0 == List::Standings)
            .count()
    };
    assert_eq!(listed(&mut app), 1, "an empty board has the room too");
    app.world_mut()
        .resource_mut::<LobbyState>()
        .challenges
        .model
        .standings = (1..=3).map(ranked).collect();
    settle(&mut app);
    assert_eq!(listed(&mut app), 1);
    let said = labels(&mut app);
    assert!(
        said.contains(&Phrase::ChallengePlaces.fill(Lang::En, &["1", "3"])),
        "{said:?}"
    );
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        crate::lobby::challenges::ask(&mut state, Action::Board(api::Board::BestTurns));
        assert!(state.challenges.model.stale);
    }
    settle(&mut app);
    let said = labels(&mut app);
    for rank in 1..=3 {
        assert!(
            said.iter()
                .any(|line| line.contains(&format!("Player {rank}"))),
            "the old rows stand until the new ones arrive: {said:?}"
        );
    }
    assert!(
        !said.contains(&Phrase::ChallengeNoScores.text(Lang::En).to_string()),
        "{said:?}"
    );
}
