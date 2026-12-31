//! The shell's header and strips over the lobby (WP0b-3; the shell design
//! §2.1, §2.5, §17): the seated strip on every screen but the room, the
//! Phone's Return pill in its place, a session that ended landing on the
//! front door with its sentence and the draft kept, and the pill reading
//! `/me` and `/lobby/stats`.

use super::super::header::HeaderPress;
#[allow(clippy::wildcard_imports)]
use super::*;
use crate::notices::NoticePress;
use crate::shellkit::header::SeatStrip;
use crate::tableseats::ChairPress;
use baylee_client_core::lobby::hosted::HostedProfile;
use baylee_client_core::lobby::strips::{LobbyStats, Me};
use baylee_client_core::lobby::{GameSeat, GameSummary, Reading};

/// The window at a size, both sides.
fn window(app: &mut App, width: f32, height: f32) {
    let mut existing = app.world_mut().query::<&mut Window>();
    if let Some(mut window) = existing.iter_mut(app.world_mut()).next() {
        window.resolution.set(width, height);
        return;
    }
    let mut window = Window::default();
    window.resolution.set(width, height);
    app.world_mut().spawn(window);
}

/// Signed in with a deck, holding a chair at a waiting room "Thursday pod"
/// (three of four chairs taken, one ready), as the listing says it.
fn seated() -> App {
    seated_as(false)
}

/// The same, hosting it when `host`.
fn seated_as(host: bool) -> App {
    let mut app = headless();
    // These frames exercise the header. A slow runner must not advance the
    // waiting room's two-second gateway poll between drawing and clicking.
    app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
        std::time::Duration::from_millis(16),
    ));
    stocked(&mut app);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        let seat = |n: u32, who: Option<&str>, you: bool, ready: bool| GameSeat {
            seat: n,
            taken: who.is_some(),
            player: who.map(str::to_string),
            you,
            ready,
            ..GameSeat::default()
        };
        state.lobby.apply(LobbyEvent::Games(GameListing {
            games: vec![GameSummary {
                id: "pod".to_string(),
                name: "Thursday pod".to_string(),
                host: Some("Maik#0012".to_string()),
                yours: host,
                state: "waiting".to_string(),
                seats: vec![
                    seat(0, Some("Maik#0012"), false, true),
                    seat(1, Some("me#0007"), true, false),
                    seat(2, Some("Ole#0009"), false, false),
                    seat(3, None, false, false),
                ],
                ..GameSummary::default()
            }],
            total: 1,
            ..GameListing::default()
        }));
        state.lobby.apply(LobbyEvent::Seated(SeatHandover {
            game_id: "pod".to_string(),
            seat: 1,
            seat_token: "st".to_string(),
            local: false,
        }));
    }
    window(&mut app, 1400.0, 900.0);
    for _ in 0..3 {
        app.update();
    }
    app
}

fn strips(app: &mut App) -> usize {
    let mut query = app.world_mut().query_filtered::<(), With<SeatStrip>>();
    query.iter(app.world()).count()
}

fn count(app: &mut App, wanted: Press) -> usize {
    presses(app).into_iter().filter(|p| *p == wanted).count()
}

/// The gateway answers what the seating asked (the listing again, and the
/// hosted models a host's room then asks for: none), so the lobby is not
/// busy and its Leave is live.
fn answered(app: &mut App) {
    answered_with(app, Vec::new());
}

/// [`answered`], the gateway listing `hosted` as the models a host's room
/// may seat.
fn answered_with(app: &mut App, hosted: Vec<HostedProfile>) {
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        let games = state.lobby.games().to_vec();
        let host = games.iter().any(|g| g.yours);
        let next = state.lobby.apply(LobbyEvent::Games(GameListing {
            total: games.len(),
            games,
            ..GameListing::default()
        }));
        // D5: a host's room asks which models it may seat as it opens, with
        // no press; a seat at somebody else's asks nothing.
        assert_eq!(
            next == Some(LobbyRequest::HostedProfiles),
            host,
            "the listing chained {next:?}"
        );
        if host {
            state.lobby.apply(LobbyEvent::HostedProfiles(hosted));
        }
        // It is from before an AI's chair could have several decks.
        state
            .lobby
            .apply(LobbyEvent::ChairDecks(Reading::Unsupported));
    }
    app.update();
    assert!(!app.world().resource::<LobbyState>().lobby.busy());
}

/// DESIGN-v5 §5: an empty chair offers AI to the host on every build, and
/// Language model only on a desktop build with its store open
/// (`tableseats::offer`; never wasm, Android or iOS, never a test): there
/// live, or off with its reason where `baylee-seat` is missing (the tests
/// below). Elsewhere it is absent, never drawn with a tag.
#[test]
fn an_empty_chair_offers_a_language_model_only_where_one_can_sit() {
    let mut app = seated_as(true);
    answered(&mut app);
    let drawn = presses(&mut app);
    assert!(drawn.contains(&Press::Shared(SharedPress::OpenMenu(ShellMenu::SeatAi(3)))));
    let llm = drawn
        .iter()
        .filter(|p| matches!(p, Press::Room(RoomPress::OpenChair(..))))
        .count();
    assert_eq!(
        crate::tableseats::offer(),
        crate::tableseats::Offer::Absent,
        "a test opens no store"
    );
    assert_eq!(llm, 0, "no Language model button where none can sit");
    assert!(
        !labels(&mut app).iter().any(|l| l.contains("desktop")),
        "and no tag saying why"
    );
}

/// The room as a desktop build offers it: `offer` stands for what
/// `tableseats::offer` would find (a test opens no store).
fn hosting_with(offer: crate::tableseats::Offer) -> App {
    hosting_listed(offer, Vec::new())
}

/// [`hosting_with`], the gateway listing `hosted` for the room.
fn hosting_listed(offer: crate::tableseats::Offer, hosted: Vec<HostedProfile>) -> App {
    let mut app = seated_as(true);
    answered_with(&mut app, hosted);
    app.world_mut()
        .resource_mut::<LobbyState>()
        .llm
        .offer_in_test = Some(offer);
    app.update();
    app
}

fn opens_chair(p: &Press) -> bool {
    matches!(p, Press::Room(RoomPress::OpenChair(_, 3)))
}

/// Disabled controls carrying a press this predicate accepts.
fn off_presses(app: &mut App, pick: impl Fn(&Press) -> bool) -> usize {
    let mut query = app
        .world_mut()
        .query_filtered::<&Press, With<crate::shellkit::controls::Disabled>>();
    query.iter(app.world()).filter(|p| pick(p)).count()
}

/// A desktop with its bridge offers the open chair a language model, live,
/// whether or not a profile is set up yet (the chair's sheet guides then).
#[test]
fn a_desktop_with_its_bridge_offers_a_language_model() {
    let mut app = hosting_with(crate::tableseats::Offer::Ready);
    assert_eq!(
        presses(&mut app).iter().filter(|p| opens_chair(p)).count(),
        1
    );
    assert_eq!(off_presses(&mut app, opens_chair), 0);
}

/// The beta.6 fault: a desktop whose install lacks `baylee-seat` drew no
/// Language model at all. It now draws it off, saying why.
#[test]
fn a_desktop_without_its_bridge_shows_the_language_model_off_with_why() {
    let mut app = hosting_with(crate::tableseats::Offer::Missing);
    assert_eq!(
        presses(&mut app).iter().filter(|p| opens_chair(p)).count(),
        0,
        "nothing to press"
    );
    assert_eq!(off_presses(&mut app, opens_chair), 1, "but drawn, off");
    let why = Phrase::RoomNoBridge.text(Lang::En);
    assert!(
        labels(&mut app).iter().any(|l| l == why),
        "its reason is drawn"
    );
}

/// A model the gateway lists, open to order.
fn hosted_sonnet() -> Vec<HostedProfile> {
    vec![HostedProfile {
        id: "sonnet".into(),
        label: "Sonnet".into(),
        vendor: "Anthropic".into(),
        kind: "api".into(),
        model: "m".into(),
        state: "available".into(),
        until_unix: None,
        available: true,
    }]
}

fn opens_hosted(p: &Press) -> bool {
    matches!(p, Press::Room(RoomPress::HostedOpen(0, 3)))
}

#[test]
fn gateway_picker_shows_the_limit_with_a_disabled_tooltip_and_refreshes() {
    let mut profiles = hosted_sonnet();
    profiles.push(HostedProfile {
        id: "paused".into(),
        label: "Paused".into(),
        state: "exhausted".into(),
        available: false,
        ..profiles[0].clone()
    });
    let mut app = hosting_listed(crate::tableseats::Offer::Absent, profiles);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.hosted_sheet = true;
        state.chair_sheet = Some(3);
    }
    app.update();
    let disabled = press_target(&mut app, Press::Room(RoomPress::HostedNothing));
    assert!(
        app.world()
            .get::<crate::shellkit::controls::Disabled>(disabled)
            .is_some()
    );
    assert!(
        app.world()
            .get::<crate::shellkit::controls::Tooltip>(disabled)
            .is_some()
    );
    let lang = app.world().resource::<LobbyState>().lobby.lang();
    assert!(
        labels(&mut app)
            .iter()
            .any(|text| text == Phrase::HostedLimit.text(lang))
    );
    assert!(presses(&mut app).contains(&Press::Room(RoomPress::HostedOrder(0, 3, 0))));
    assert!(!presses(&mut app).contains(&Press::Room(RoomPress::HostedOrder(0, 3, 1))));
    tap(&mut app, disabled);
    app.update();
    assert!(!app.world().resource::<LobbyState>().lobby.busy());
    assert!(app.world().resource::<LobbyState>().hosted_sheet);
    assert!(presses(&mut app).contains(&Press::Room(RoomPress::HostedRefresh)));
    assert_eq!(
        app.world_mut()
            .resource_mut::<LobbyState>()
            .lobby
            .list_hosted(),
        Some(LobbyRequest::HostedProfiles)
    );
    assert!(!app.world().resource::<LobbyState>().lobby.hosted_listed());
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .apply(LobbyEvent::HostedProfiles(Vec::new()));
    app.update();
    assert!(
        !presses(&mut app)
            .iter()
            .any(|p| matches!(p, Press::Room(RoomPress::HostedOrder(..))))
    );
}

/// D5: a hosted model runs beside the gateway, so its entry never waits on
/// this machine's bridge. Whatever the local control is (live, off for a
/// missing bridge, or not drawn at all), the open chair offers the
/// gateway's model, live, from the start: no chair was opened to ask.
#[test]
fn the_gateway_model_is_offered_whatever_the_local_bridge() {
    use crate::tableseats::Offer;
    for (offer, local_live, local_off) in [
        (Offer::Ready, 1, 0),
        (Offer::Missing, 0, 1),
        (Offer::Absent, 0, 0),
    ] {
        let mut app = hosting_listed(offer, hosted_sonnet());
        assert_eq!(app.world().resource::<LobbyState>().chair_sheet, None);
        let drawn = presses(&mut app);
        assert_eq!(
            drawn.iter().filter(|p| opens_hosted(p)).count(),
            1,
            "{offer:?}: the gateway's model, live"
        );
        assert_eq!(
            drawn.iter().filter(|p| opens_chair(p)).count(),
            local_live,
            "{offer:?}: the local control, live"
        );
        assert_eq!(
            off_presses(&mut app, opens_chair),
            local_off,
            "{offer:?}: the local control, off"
        );
        assert_eq!(off_presses(&mut app, opens_hosted), 0);
    }
}

/// A list that holds no model open to this account offers no entry.
#[test]
fn an_empty_hosted_list_offers_no_gateway_model() {
    let mut app = hosting_with(crate::tableseats::Offer::Missing);
    assert_eq!(
        presses(&mut app).iter().filter(|p| opens_hosted(p)).count(),
        0
    );
}

/// What a test says this machine's settings file holds.
fn machine_file(app: &mut App, json: Option<&str>) {
    let settings = json.map(|json| serde_json::from_str(json).expect("a settings file"));
    app.world_mut()
        .resource_mut::<LobbyState>()
        .llm
        .file_in_test(settings);
}

/// A file with one profile, a model of the catalog's that takes efforts.
const ONE_ADAPTER: &str = r#"{"profiles": {"sonnet": {"provider": "anthropic",
                                                     "model": "claude-sonnet-5-5"}}}"#;

fn chair_press(press: ChairPress) -> Press {
    Press::Room(RoomPress::Chair(0, press))
}

fn opens_menu(menu: ShellMenu) -> Press {
    Press::Shared(SharedPress::OpenMenu(menu))
}

/// A chair's sheet with no adapter in the settings file says what to do
/// first and adds one right there: nobody is sent to Settings for it, and
/// what cannot be chosen yet is drawn off, in its place.
#[test]
fn a_chair_without_an_adapter_adds_one_in_its_own_sheet() {
    let mut app = hosting_with(crate::tableseats::Offer::Ready);
    machine_file(&mut app, None);
    press(&mut app, Press::Room(RoomPress::OpenChair(0, 3)));
    let guide = Phrase::ChairEmpty.text(Lang::En);
    assert!(labels(&mut app).iter().any(|l| l == guide), "the guide");
    assert!(
        presses(&mut app).contains(&opens_menu(ShellMenu::ChairAdd)),
        "Add is live"
    );
    for off in [
        opens_menu(ShellMenu::ChairAdapter),
        opens_menu(ShellMenu::ChairModel),
        opens_menu(ShellMenu::ChairEffort),
        chair_press(ChairPress::Seat),
    ] {
        assert_eq!(
            off_presses(&mut app, |p| *p == off),
            1,
            "{off:?}: drawn, off"
        );
    }
    // The menu lists what can be added; with no agent CLI found on this
    // machine, those are the adapters that need none.
    press(&mut app, opens_menu(ShellMenu::ChairAdd));
    let adds = presses(&mut app)
        .into_iter()
        .filter(|p| matches!(p, Press::Room(RoomPress::Chair(0, ChairPress::Add(_)))))
        .count();
    assert!(adds > 0, "the Add menu has rows");
    let state = app.world().resource::<LobbyState>();
    assert_eq!(state.llm.planned(3), None, "nothing is planned");
    assert_eq!(state.chair_sheet, Some(3));
}

/// The list of adapters to add offers the APIs the file has no profile for,
/// and no agent CLI at all.
#[test]
fn only_api_adapters_are_offered_to_add() {
    use baylee_client_core::llmseat::seating::Preset;
    let mut app = hosting_with(crate::tableseats::Offer::Ready);
    machine_file(&mut app, None);
    press(&mut app, Press::Room(RoomPress::OpenChair(0, 3)));
    press(&mut app, opens_menu(ShellMenu::ChairAdd));
    let drawn = presses(&mut app);
    assert!(
        drawn.contains(&chair_press(ChairPress::Add(Preset::Anthropic))),
        "an API adapter is offered"
    );
    let offered = drawn
        .iter()
        .filter(|press| matches!(press, Press::Room(RoomPress::Chair(_, ChairPress::Add(_)))))
        .count();
    assert_eq!(
        offered,
        Preset::ALL.len(),
        "every ready-made adapter is an API"
    );
}

/// The sheet chooses on a draft: opening it and choosing in its dropdowns
/// plans nothing (no bridge starts), Cancel forgets the choice, and only
/// Seat makes it the chair's plan.
#[test]
fn a_chairs_sheet_plans_nothing_until_seat() {
    let mut app = hosting_with(crate::tableseats::Offer::Ready);
    machine_file(&mut app, Some(ONE_ADAPTER));
    press(&mut app, Press::Room(RoomPress::OpenChair(0, 3)));
    {
        let state = app.world().resource::<LobbyState>();
        let draft = state.llm.draft().expect("the sheet's draft");
        assert_eq!(
            draft.model.as_ref().map(|m| m.profile.as_str()),
            Some("sonnet"),
            "the file's first adapter"
        );
        assert_eq!(state.llm.planned(3), None, "opening plans nothing");
    }
    assert!(
        presses(&mut app).contains(&chair_press(ChairPress::Seat)),
        "a new chair can be seated as the sheet opens"
    );

    // An effort from its dropdown: one press opens the menu, the next takes
    // the row and closes it.
    press(&mut app, opens_menu(ShellMenu::ChairEffort));
    assert_eq!(
        app.world().resource::<LobbyState>().menu,
        Some(ShellMenu::ChairEffort)
    );
    press(&mut app, chair_press(ChairPress::Effort(Some(0))));
    {
        let state = app.world().resource::<LobbyState>();
        assert_eq!(state.menu, None, "the choice closes its menu");
        let effort = state
            .llm
            .draft()
            .and_then(|draft| draft.model.as_ref())
            .and_then(|model| model.effort.clone());
        assert!(effort.is_some(), "the draft took the effort");
        assert_eq!(state.llm.planned(3), None, "choosing plans nothing");
    }

    // Cancel forgets it.
    press(&mut app, Press::Room(RoomPress::CloseChair));
    {
        let state = app.world().resource::<LobbyState>();
        assert_eq!(state.chair_sheet, None);
        assert!(state.llm.draft().is_none());
        assert_eq!(state.llm.planned(3), None);
    }

    // Seat plans it and puts the sheet away.
    press(&mut app, Press::Room(RoomPress::OpenChair(0, 3)));
    press(&mut app, chair_press(ChairPress::Seat));
    let state = app.world().resource::<LobbyState>();
    assert_eq!(state.chair_sheet, None, "the sheet is put away");
    assert_eq!(
        state.llm.planned(3).map(|model| model.profile.as_str()),
        Some("sonnet"),
        "the chair is planned"
    );
}

/// Every choice in the sheet is one dropdown, whatever the catalog holds:
/// the models and efforts are a menu's rows, never a row of buttons.
#[test]
fn a_chairs_models_and_efforts_are_dropdowns() {
    let mut app = hosting_with(crate::tableseats::Offer::Ready);
    machine_file(&mut app, Some(ONE_ADAPTER));
    press(&mut app, Press::Room(RoomPress::OpenChair(0, 3)));
    let is_row = |p: &Press| {
        matches!(
            p,
            Press::Room(RoomPress::Chair(
                0,
                ChairPress::Model(_) | ChairPress::Effort(_) | ChairPress::Adapter(_)
            ))
        )
    };
    assert_eq!(
        presses(&mut app).iter().filter(|p| is_row(p)).count(),
        0,
        "closed, the sheet draws no row of choices"
    );
    press(&mut app, opens_menu(ShellMenu::ChairModel));
    let models = app
        .world()
        .resource::<LobbyState>()
        .llm
        .draft_models()
        .len();
    assert!(models > 1, "the catalog offers several models");
    assert_eq!(
        presses(&mut app).iter().filter(|p| is_row(p)).count(),
        models,
        "open, the menu lists each model once"
    );
}

/// The seat's menu asks before it removes a player, and names whom: the
/// player the question was about, whoever sits there by the time of the yes.
#[test]
fn a_player_is_removed_only_after_the_question() {
    let mut app = seated_as(true);
    answered(&mut app);
    let ask = Press::Room(RoomPress::RemovePlayer(0, 2));
    press(
        &mut app,
        Press::Shared(SharedPress::OpenMenu(ShellMenu::Seat(2))),
    );
    assert_eq!(count(&mut app, ask), 0, "an older gateway");
    press(&mut app, Press::Shared(SharedPress::CloseMenu));
    let sits = |app: &mut App, player: &str| {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        let mut games = state.lobby.games().to_vec();
        games[0].seats[2].removable = true;
        games[0].seats[2].player = Some(player.to_owned());
        state.lobby.apply(LobbyEvent::Games(GameListing::of(games)));
        app.update();
    };
    sits(&mut app, "Ole#0009");
    press(
        &mut app,
        Press::Shared(SharedPress::OpenMenu(ShellMenu::Seat(2))),
    );
    press(&mut app, ask);
    let lang = app.world().resource::<LobbyState>().lobby.lang();
    let question = Phrase::RemovePlayerQuestion.fill(lang, &["Ole#0009"]);
    assert!(
        labels(&mut app).contains(&question),
        "the question names them"
    );
    assert!(!app.world().resource::<LobbyState>().lobby.busy());
    // Somebody else sat down while the question stood.
    sits(&mut app, "Pia#0010");
    press(&mut app, Press::Shared(SharedPress::ConfirmDestructive));
    {
        let state = app.world().resource::<LobbyState>();
        assert!(state.confirmation.is_none());
        assert!(!state.lobby.busy(), "Pia was not meant");
        let gone = Phrase::RemovePlayerGone.fill(lang, &["Ole#0009"]);
        assert_eq!(state.lobby.status(), gone);
    }
    press(
        &mut app,
        Press::Shared(SharedPress::OpenMenu(ShellMenu::Seat(2))),
    );
    press(&mut app, ask);
    press(&mut app, Press::Shared(SharedPress::ConfirmDestructive));
    assert!(
        app.world().resource::<LobbyState>().lobby.busy(),
        "it went out"
    );
}

/// DESIGN-v5 §5 "Leaving": the host's Leave hands the table on, so it is
/// asked first and sends nothing until the answer; a guest's leaves at once.
#[test]
fn the_hosts_leave_is_asked_first() {
    let mut app = seated_as(true);
    answered(&mut app);
    press(&mut app, Press::Room(RoomPress::LeaveTable(0)));
    {
        let state = app.world().resource::<LobbyState>();
        assert!(
            matches!(
                state.confirmation,
                Some(super::super::confirm::Destructive::LeaveHosting(ref id)) if id == "pod"
            ),
            "asked"
        );
        assert!(!state.lobby.busy(), "nothing sent before the answer");
    }
    assert!(
        labels(&mut app)
            .iter()
            .any(|l| l == "Leave \u{201c}Thursday pod\u{201d}?"),
        "the question names the table"
    );
    press(&mut app, Press::Shared(SharedPress::ConfirmDestructive));
    let state = app.world().resource::<LobbyState>();
    assert!(state.confirmation.is_none());
    assert!(state.lobby.busy(), "the leave went out");

    let mut app = seated();
    answered(&mut app);
    press(&mut app, Press::Room(RoomPress::LeaveTable(0)));
    let state = app.world().resource::<LobbyState>();
    assert!(state.confirmation.is_none(), "a guest is not asked");
    assert!(state.lobby.busy());
}

/// §2.1, M-7: the seated strip stands on every screen but the room — the
/// room is what it returns to and has its own Leave.
#[test]
fn the_strip_is_on_every_screen_but_the_room() {
    let mut app = seated();
    assert_eq!(strips(&mut app), 0, "the room draws no strip");
    assert!(
        labels(&mut app).iter().all(|l| !l.starts_with("Seated at")),
        "nor its sentence"
    );

    // Settings, over the room.
    app.world_mut().resource_mut::<LobbyState>().settings = SettingsPane::Open;
    app.update();
    assert_eq!(strips(&mut app), 1, "Settings");
    assert!(
        labels(&mut app)
            .iter()
            .any(|l| l == "Seated at \u{201c}Thursday pod\u{201d} · 3 of 4 seated · 1 ready"),
        "the strip says where and how full"
    );
    assert_eq!(count(&mut app, Press::Header(HeaderPress::Leave)), 1);
    // Return closes what stands over the room.
    press(&mut app, Press::Header(HeaderPress::Return));
    assert!(!app.world().resource::<LobbyState>().settings.is_open());
    assert_eq!(strips(&mut app), 0, "back in the room");

    // The builder.
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        let _ = state.lobby.build_deck();
    }
    app.update();
    assert_eq!(
        *app.world().resource::<LobbyState>().lobby.screen(),
        Screen::Build
    );
    assert_eq!(strips(&mut app), 1, "the builder");
}

/// S4-3: on a Phone the strip folds into the header as the gold Return pill
/// in the gateway dot's place, and no strip is drawn; wider, the strip
/// stands and the header has no Return of its own.
#[test]
fn a_phone_header_returns_and_draws_no_strip() {
    let mut app = seated();
    app.world_mut().resource_mut::<LobbyState>().settings = SettingsPane::Open;
    app.update();
    assert_eq!(strips(&mut app), 1);
    assert_eq!(
        count(&mut app, Press::Header(HeaderPress::Return)),
        1,
        "the strip's Return only"
    );
    window(&mut app, 844.0, 390.0);
    app.update();
    assert_eq!(strips(&mut app), 0, "a Phone draws no strip");
    assert_eq!(
        count(&mut app, Press::Header(HeaderPress::Return)),
        1,
        "the header's Return pill"
    );
    assert_eq!(
        count(&mut app, Press::Header(HeaderPress::Gateway)),
        0,
        "in the gateway dot's place"
    );
    assert!(labels(&mut app).iter().any(|l| l == "Return"));
}

/// DESIGN-v5 §4, §17 WP2: while my game is being played, Play's hero leads
/// with the gold Return and its two starts stand disabled with the reason;
/// on a Phone the header's pill is the way back and the hero has no Return.
#[test]
fn while_my_game_runs_the_hero_returns_and_its_starts_wait() {
    let mut app = headless();
    stocked(&mut app);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.lobby.apply(LobbyEvent::Games(GameListing {
            games: vec![GameSummary {
                id: "pod".to_string(),
                name: "Thursday pod".to_string(),
                host: Some("me#0007".to_string()),
                yours: true,
                state: "playing".to_string(),
                seats: vec![
                    GameSeat {
                        seat: 0,
                        taken: true,
                        player: Some("me#0007".to_string()),
                        you: true,
                        ..GameSeat::default()
                    },
                    GameSeat {
                        seat: 1,
                        taken: true,
                        player: Some("Ole#0009".to_string()),
                        ..GameSeat::default()
                    },
                ],
                ..GameSummary::default()
            }],
            total: 1,
            ..GameListing::default()
        }));
    }
    window(&mut app, 1400.0, 900.0);
    for _ in 0..3 {
        app.update();
    }
    let off = |app: &mut App, wanted: Press| {
        let mut query = app
            .world_mut()
            .query_filtered::<&Press, With<crate::shellkit::controls::Disabled>>();
        query.iter(app.world()).any(|p| *p == wanted)
    };
    // The hero's Return is its stop "return"; a table row has its own.
    let hero_return = |app: &mut App| {
        let mut query = app
            .world_mut()
            .query::<(&Press, &crate::shellkit::focus::Stop)>();
        query
            .iter(app.world())
            .filter(|(p, s)| **p == Press::Play(PlayPress::Return) && s.id == "return")
            .count()
    };
    assert_eq!(hero_return(&mut app), 0, "return belongs to the header");
    assert!(!presses(&mut app).contains(&Press::Play(PlayPress::PlayHouse)));
    assert!(
        off(&mut app, Press::Play(PlayPress::CreateTable)),
        "Create table waits"
    );
    window(&mut app, 844.0, 390.0);
    app.update();
    app.update();
    assert_eq!(hero_return(&mut app), 0, "no hero Return");
    assert_eq!(
        count(&mut app, Press::Header(HeaderPress::Return)),
        1,
        "the header's pill"
    );
    assert!(!presses(&mut app).contains(&Press::Play(PlayPress::PlayHouse)));
}

/// DESIGN-v5 §5 (S4-2): the Create-table sheet's Players is a segmented
/// control, and a stepper where the window is too narrow for the row. A
/// phone held sideways has the width: one tap names the number.
#[test]
fn players_is_a_stepper_only_in_a_narrow_window() {
    for (width, height, stepper) in [
        (1400.0, 900.0, false),
        (844.0, 390.0, false),
        (700.0, 900.0, true),
    ] {
        let mut app = headless();
        stocked(&mut app);
        window(&mut app, width, height);
        for _ in 0..3 {
            app.update();
        }
        press(&mut app, Press::Play(PlayPress::CreateTable));
        app.update();
        let drawn = presses(&mut app);
        assert_eq!(
            drawn.contains(&Press::Play(PlayPress::StepPlayers(true))),
            stepper,
            "{width}: stepper"
        );
        assert_eq!(
            drawn.contains(&Press::Play(PlayPress::Players(3))),
            !stepper,
            "{width}: segments"
        );
    }
}

/// §2.5 (S4-12): a `401` on the feed or a request lands on the front door
/// with the sentence, and what was being written is kept.
#[test]
fn a_session_that_ended_lands_on_the_front_door_with_the_draft_kept() {
    let mut app = headless();
    stocked(&mut app);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        let _ = state.lobby.build_deck();
        let builder = state.lobby.builder_mut();
        builder.set_name("Weltenbaum");
        assert!(builder.add(0, Zone::Main), "a card is added");
    }
    app.update();
    let draft = app
        .world()
        .resource::<LobbyState>()
        .lobby
        .builder()
        .entries(Zone::Main)
        .to_vec();
    assert!(!draft.is_empty());
    app.world()
        .resource::<Mailbox>()
        .0
        .lock()
        .expect("mailbox")
        .push(Reply::Expired);
    app.update();
    app.update();
    let state = app.world().resource::<LobbyState>();
    assert!(matches!(state.lobby.screen(), Screen::SignIn { .. }));
    assert_eq!(
        state.lobby.status(),
        "Signed out \u{2014} your session ended · Sign in again"
    );
    assert_eq!(state.lobby.builder().entries(Zone::Main), draft.as_slice());
    assert_eq!(state.lobby.builder().name(), "Weltenbaum");
}

fn stats_generation(app: &App) -> u64 {
    app.world()
        .resource::<LobbyState>()
        .lobby
        .stats_generation()
}

/// The account pill names `/me`'s handle. The three compact totals and
/// the labeled details both reflect the same signed-in gateway.
#[test]
fn the_pills_read_me_and_the_stats() {
    let mut app = headless();
    stocked(&mut app);
    {
        // No gateway address: nothing here may reach the network, whose
        // answers would land inside what is measured.
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.lobby.apply(LobbyEvent::Games(GameListing::default()));
    }
    window(&mut app, 1920.0, 1080.0);
    app.update();
    let pending = labels(&mut app);
    assert!(pending.iter().any(|l| l == "— online"), "{pending:?}");
    assert!(!pending.iter().any(|l| l == "0 online"));
    {
        let mailbox = app.world().resource::<Mailbox>().clone();
        let epoch = app.world().resource::<LobbyState>().gateway_epoch;
        let mut box_ = mailbox.0.lock().expect("mailbox");
        box_.push(Reply::Remote(
            epoch,
            Box::new(Reply::Me(Me {
                handle: "AceVik#0007".to_string(),
                guest: false,
            })),
        ));
        box_.push(Reply::Remote(
            epoch,
            Box::new(Reply::Stats(
                stats_generation(&app),
                LobbyStats {
                    players_online: 12,
                    tables_waiting: 3,
                    games_running: 4,
                },
            )),
        ));
    }
    app.update();
    app.update();
    let drawn = labels(&mut app);
    // The pill writes the name and, quieter after it, the tag.
    assert!(drawn.iter().any(|l| l == "AceVik"), "{drawn:?}");
    assert!(drawn.iter().any(|l| l == "#0007"), "{drawn:?}");
    assert!(drawn.iter().any(|l| l == "12 online"), "{drawn:?}");
    assert!(!drawn.iter().any(|l| l == "Connection"));
    // A second, equal answer changes nothing (no rebuild).
    let before = app.world().resource::<UiRebuilds>().total;
    {
        let mailbox = app.world().resource::<Mailbox>().clone();
        let epoch = app.world().resource::<LobbyState>().gateway_epoch;
        mailbox.0.lock().expect("mailbox").push(Reply::Remote(
            epoch,
            Box::new(Reply::Stats(
                stats_generation(&app),
                LobbyStats {
                    players_online: 12,
                    tables_waiting: 3,
                    games_running: 4,
                },
            )),
        ));
    }
    app.update();
    app.update();
    let r = app.world().resource::<UiRebuilds>();
    assert_eq!(
        r.total, before,
        "state {} prefs {} cast {} frame {}",
        r.state, r.prefs, r.cast, r.frame
    );
    press(&mut app, Press::Header(HeaderPress::Gateway));
    let details = labels(&mut app);
    for value in [
        "12",
        "3",
        "4",
        Phrase::GatewayOnlinePlayers.text(Lang::En),
        Phrase::GatewayWaitingLabel.text(Lang::En),
        Phrase::GatewayRunningLabel.text(Lang::En),
        Phrase::GatewayListedTables.text(Lang::En),
        Phrase::GatewayWatchable.text(Lang::En),
    ] {
        assert!(details.iter().any(|label| label == value), "{details:?}");
    }
}

#[test]
fn gateway_metrics_update_while_the_header_and_page_stay_mounted() {
    use crate::shellkit::header::GatewayMetric;

    let mut app = headless();
    app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
        std::time::Duration::from_millis(16),
    ));
    stocked(&mut app);
    // Let poll bind the signed-in preferences and draw the first page
    // before measuring the cost of a stats-only reply.
    let epoch = app.world().resource::<LobbyState>().gateway_epoch;
    let mailbox = app.world().resource::<Mailbox>().clone();
    mailbox.0.lock().unwrap().push(Reply::Remote(
        epoch,
        Box::new(Reply::Event(LobbyEvent::Games(GameListing::default()))),
    ));
    window(&mut app, 1920., 1080.);
    for _ in 0..4 {
        app.update();
    }
    let mut metrics = app.world_mut().query::<(Entity, &GatewayMetric, &Text)>();
    let mut read = |app: &App| {
        metrics
            .iter(app.world())
            .find(|(_, kind, _)| **kind == GatewayMetric::Online)
            .map(|(e, _, label)| (e, label.0.clone()))
            .expect("online metric")
    };
    let (before, initial) = read(&app);
    assert_eq!(initial, "— online");
    let rebuilds = app.world().resource::<UiRebuilds>().total;
    for (count, label) in [(0, "0 online"), (1, "1 online"), (2500, "2,500 online")] {
        let stats = LobbyStats {
            players_online: count,
            ..Default::default()
        };
        let reply = if count == 1 {
            Reply::Event(LobbyEvent::Games(GameListing {
                stats: Some(stats),
                ..GameListing::default()
            }))
        } else {
            Reply::Stats(stats_generation(&app), stats)
        };
        mailbox
            .0
            .lock()
            .unwrap()
            .push(Reply::Remote(epoch, Box::new(reply)));
        app.update();
        app.update();
        assert_eq!(read(&app), (before, label.to_owned()));
        let draws = app.world().resource::<UiRebuilds>();
        assert_eq!(
            draws.total, rebuilds,
            "{label}: state {} prefs {} cast {} frame {}",
            draws.state, draws.prefs, draws.cast, draws.frame,
        );
    }
}

#[test]
fn gateway_details_follow_pushes_in_place_and_ignore_late_http_totals() {
    let mut app = headless();
    app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
        std::time::Duration::from_millis(16),
    ));
    stocked(&mut app);
    window(&mut app, 1920., 1080.);
    let mailbox = app.world().resource::<Mailbox>().clone();
    let epoch = app.world().resource::<LobbyState>().gateway_epoch;
    let post = |reply| {
        mailbox
            .0
            .lock()
            .unwrap()
            .push(Reply::Remote(epoch, Box::new(reply)));
    };
    post(Reply::Event(LobbyEvent::Games(GameListing::default())));
    for _ in 0..4 {
        app.update();
    }
    press(&mut app, Press::Header(HeaderPress::Gateway));
    app.update();
    let hint = app
        .world_mut()
        .query::<(Entity, &Text)>()
        .iter(app.world())
        .find(|(_, words)| words.0 == Phrase::GatewayStatsPending.text(Lang::En))
        .expect("waiting for gateway totals")
        .0;
    let stale = stats_generation(&app);
    let totals = |count| LobbyStats {
        players_online: count,
        tables_waiting: 14,
        games_running: 15,
    };
    post(Reply::Event(LobbyEvent::Games(GameListing {
        stats: Some(totals(42)),
        ..GameListing::default()
    })));
    post(Reply::Stats(stale, totals(99)));
    app.update();
    assert_eq!(
        app.world().get::<Text>(hint).expect("panel retained").0,
        Phrase::GatewayPresenceHint.text(Lang::En)
    );
    let drawn = labels(&mut app);
    for value in ["42 online", "42", "14", "15"] {
        assert!(drawn.iter().any(|label| label == value), "{drawn:?}");
    }
    let issued = stats_generation(&app);
    post(Reply::Event(LobbyEvent::GatewayLost));
    post(Reply::Stats(issued, totals(99)));
    app.update();
    assert!(app.world().resource::<LobbyState>().lobby.stats().is_none());
    assert!(presses(&mut app).contains(&Press::Header(HeaderPress::RetryNow)));
    post(Reply::Stats(stats_generation(&app), totals(23)));
    app.update();
    let drawn = labels(&mut app);
    assert!(drawn.iter().any(|label| label == "23 online"), "{drawn:?}");
    assert!(!presses(&mut app).contains(&Press::Header(HeaderPress::RetryNow)));
}

#[test]
fn a_narrow_header_shows_the_player_count_and_replaces_it_when_unreachable() {
    use crate::shellkit::header::GatewayMetric;
    let mut app = headless();
    stocked(&mut app);
    let state = &mut app.world_mut().resource_mut::<LobbyState>().lobby;
    state.apply(LobbyEvent::Games(GameListing {
        stats: Some(LobbyStats {
            players_online: 31,
            tables_waiting: 2,
            games_running: 4,
        }),
        ..GameListing::default()
    }));
    window(&mut app, 920., 720.);
    app.update();
    let mut readings = app.world_mut().query::<(&GatewayMetric, &Text)>();
    let (kind, text) = readings.single(app.world()).expect("one compact statistic");
    assert_eq!((*kind, text.0.as_str()), (GatewayMetric::Compact, "31"));
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .apply(LobbyEvent::GatewayLost);
    app.update();
    assert!(readings.iter(app.world()).next().is_none());
    press(&mut app, Press::Header(HeaderPress::Gateway));
    assert!(presses(&mut app).contains(&Press::Header(HeaderPress::RetryNow)));
}

/// The bell rings for somebody sitting down at the player's table: its count
/// on the header, and a toast.
#[test]
fn the_bell_rings_when_somebody_sits_down() {
    let mut app = seated();
    app.world_mut().resource_mut::<LobbyState>().settings = SettingsPane::Open;
    app.update();
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        let mut listing = GameListing {
            games: state.lobby.games().to_vec(),
            total: 1,
            ..GameListing::default()
        };
        listing.games[0].seats[3].taken = true;
        listing.games[0].seats[3].player = Some("Lina#0031".to_string());
        state.lobby.apply(LobbyEvent::Games(listing));
    }
    app.update();
    app.update();
    let state = app.world().resource::<LobbyState>();
    assert_eq!(state.bell.unread(), 2, "joined, and the table is full");
    let drawn = labels(&mut app);
    assert!(
        drawn.iter().any(|l| l == "2"),
        "the count on the bell: {drawn:?}"
    );
    let mut lanes = app
        .world_mut()
        .query_filtered::<(), With<crate::notices::place::ToastLane>>();
    assert_eq!(lanes.iter(app.world()).count(), 1, "a toast");
    // Opening the bell reads it.
    press(&mut app, Press::Header(HeaderPress::Bell));
    assert_eq!(app.world().resource::<LobbyState>().bell.unread(), 0);
    assert!(labels(&mut app).iter().any(|l| l == TABLE_FULL));
}

/// Two events can have the same timestamp. A later one leaves the first
/// line, its words and the list's scroll alive.
#[test]
fn the_open_bell_keeps_its_rows_across_a_listing_update() {
    use baylee_client_core::lobby::strips::BellItem;
    let mut app = seated();
    let at = crate::wallclock::unix();
    app.world_mut()
        .resource_mut::<LobbyState>()
        .bell
        .ring(BellItem::Filled, at);
    press(&mut app, Press::Header(HeaderPress::Bell));
    app.update();
    let rows = |app: &mut App| {
        let world = app.world_mut();
        let mut texts = world.query::<(Entity, &Text)>();
        texts
            .iter(world)
            .filter_map(|(id, t)| {
                if t.0 != TABLE_FULL {
                    return None;
                }
                let list = std::iter::successors(Some(id), |e| {
                    world.get::<ChildOf>(*e).map(ChildOf::parent)
                })
                .find(|e| {
                    world
                        .get::<crate::shellkit::surfaces::SheetScroller>(*e)
                        .is_some()
                })?;
                Some((id, list))
            })
            .collect::<Vec<_>>()
    };
    let before = rows(&mut app);
    assert_eq!(before.len(), 1);
    app.world_mut()
        .resource_mut::<LobbyState>()
        .bell
        .ring(BellItem::Filled, at);
    app.update();
    app.update();
    let after = rows(&mut app);
    assert_eq!(after.len(), 2);
    assert!(after.contains(&before[0]));
}

/// Presses and lets go of a key, and lets the screen follow it.
fn key(app: &mut App, code: KeyCode, logical: Key) {
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(code);
    app.world_mut()
        .resource_mut::<Messages<KeyboardInput>>()
        .write(pressed(code, logical));
    app.update();
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .release(code);
    app.update();
    app.update();
}

/// The stop that has the ring.
fn stop(app: &mut App) -> Option<(&'static str, u16)> {
    let focused = app
        .world()
        .resource::<bevy::input_focus::InputFocus>()
        .get()?;
    app.world()
        .get::<crate::shellkit::focus::Stop>(focused)
        .map(|s| (s.id, s.item))
}

/// Draft, Sealed and Chaos Draft are ways to another page: an arrow only
/// walks along them, and Enter follows the one it stands on.
#[test]
fn the_ways_to_the_packs_are_followed_by_enter_alone() {
    let mut app = headless();
    stocked(&mut app);
    window(&mut app, 1400.0, 900.0);
    for _ in 0..3 {
        app.update();
    }
    app.world_mut().resource_mut::<LobbyState>().play.every_kind = true;
    press(&mut app, Press::Play(PlayPress::CreateTable));
    app.update();
    for _ in 0..12 {
        if stop(&mut app).is_some_and(|s| s.0 == "packs") {
            break;
        }
        key(&mut app, KeyCode::Tab, Key::Tab);
    }
    assert_eq!(stop(&mut app), Some(("packs", 0)));
    key(&mut app, KeyCode::ArrowRight, Key::ArrowRight);
    assert_eq!(stop(&mut app), Some(("packs", 1)));
    let state = app.world().resource::<LobbyState>();
    assert!(state.play.sheet.is_some(), "the arrow left the page");
    assert!(!state.draft.opened_page());
    key(&mut app, KeyCode::Enter, Key::Enter);
    let state = app.world().resource::<LobbyState>();
    assert!(state.play.sheet.is_none(), "Enter followed it");
    assert!(state.draft.opened_page());
}

/// `docs/client-lobby/create.md`: in the Create-table sheet the arrows choose
/// along a radio group (players, template), and Enter on a choice is
/// Open table.
#[test]
fn the_sheets_choices_are_chosen_by_the_arrows_and_enter_opens() {
    use baylee_client_core::lobby::play::Kind;
    use bevy::input_focus::{FocusCause, InputFocus, InputFocusVisible};
    let mut app = headless();
    stocked(&mut app);
    window(&mut app, 1400.0, 900.0);
    for _ in 0..3 {
        app.update();
    }
    press(&mut app, Press::Play(PlayPress::CreateTable));
    app.update();
    let draft = |app: &App| {
        app.world()
            .resource::<LobbyState>()
            .play
            .sheet
            .as_ref()
            .map(|(d, _)| d.clone())
    };
    key(&mut app, KeyCode::Tab, Key::Tab);
    assert_eq!(stop(&mut app).map(|s| s.0), Some("password"));
    key(&mut app, KeyCode::Tab, Key::Tab);
    assert_eq!(stop(&mut app).map(|s| s.0), Some("players"));
    key(&mut app, KeyCode::Tab, Key::Tab);
    assert_eq!(
        stop(&mut app).map(|s| s.0),
        Some("kinds"),
        "{:?}",
        stop(&mut app)
    );
    // A finger that goes down on another choice takes the focus there and
    // hides the ring. It may be the start of a swipe, so nothing is chosen.
    for (at, ring) in [(1, false), (0, false), (0, true)] {
        let mut stops = app
            .world_mut()
            .query::<(Entity, &crate::shellkit::focus::Stop)>();
        let tile = stops
            .iter(app.world())
            .find(|(_, stop)| stop.id == "kinds" && stop.item == at)
            .map(|(tile, _)| tile)
            .expect("the tile");
        let world = app.world_mut();
        world
            .resource_mut::<InputFocus>()
            .set(tile, FocusCause::Pressed);
        world.resource_mut::<InputFocusVisible>().0 = ring;
        app.update();
        assert_eq!(draft(&app).map(|d| d.kind), Some(Kind::FreeForAll), "{at}");
    }
    app.world_mut()
        .resource_mut::<Messages<KeyboardInput>>()
        .write(pressed(KeyCode::ArrowRight, Key::ArrowRight));
    app.update();
    assert_eq!(stop(&mut app), Some(("kinds", 1)));
    assert_eq!(
        draft(&app).map(|d| d.kind),
        Some(Kind::Teams),
        "the arrow chose"
    );
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::Enter);
    app.world_mut()
        .resource_mut::<Messages<KeyboardInput>>()
        .write(pressed(KeyCode::Enter, Key::Enter));
    app.update();
    let state = app.world().resource::<LobbyState>();
    assert!(state.play.sheet.is_none(), "Enter opened the table");
    assert!(state.lobby.busy(), "the table was asked for");
}

/// The header's brand is the logo, an image named "Baylee" for assistive
/// technology, and no text node says the brand any more.
#[test]
fn the_header_wears_the_logo_and_no_wordmark() {
    let mut app = seated();
    let mut marks = app
        .world_mut()
        .query_filtered::<(&ImageNode, &bevy::a11y::AccessibilityNode), With<crate::shellkit::header::BrandMark>>();
    let found: Vec<_> = marks
        .iter(app.world())
        .map(|(_, a11y)| a11y.label().map(str::to_string))
        .collect();
    assert_eq!(found, vec![Some("Baylee".to_string())]);
    let mut texts = app.world_mut().query::<&Text>();
    assert!(
        texts.iter(app.world()).all(|t| t.0 != "Baylee"),
        "a text node still says the brand"
    );
}

/// The logo's cut is the smallest at least as tall as it is drawn, and the
/// largest past that: never stretched up from a small one.
#[test]
fn the_logo_picks_the_cut_its_height_asks_for() {
    use crate::shellkit::header::cut_for;
    assert_eq!(cut_for(36.0), 0);
    assert_eq!(cut_for(48.0), 0);
    assert_eq!(cut_for(49.0), 1);
    assert_eq!(cut_for(90.0), 1);
    assert_eq!(cut_for(150.0), 2);
    assert_eq!(cut_for(400.0), 2);
}

/// The lane, the `About` footer pill and the update card hold the same corner
/// of the lobby. Alone the lane rests one gap above the footer pill; with a
/// card it stands on the card, right edges in line and one gap above, wherever
/// the card was moved to (the friends drawer pushes it left) and however tall
/// it grew.
#[test]
fn the_toast_lane_stands_on_the_update_card_and_not_over_it() {
    use super::super::front::door::{FOOTER_BOTTOM, FOOTER_PILL_H};
    use crate::notices::place::LaneRest;
    let rest = LaneRest {
        edge: 16.0,
        gap: 8.0,
    };
    let above_about = FOOTER_BOTTOM + FOOTER_PILL_H + rest.gap;
    assert_eq!(rest.place(None), (Val::Px(16.0), Val::Px(above_about)));
    // Wider desktop gaps keep one full gap above the About pill too.
    let wide = LaneRest {
        edge: 20.0,
        gap: 12.0,
    };
    assert_eq!(
        wide.place(None),
        (Val::Px(20.0), Val::Px(FOOTER_BOTTOM + FOOTER_PILL_H + 12.0))
    );
    // A card 16 from the right whose top is 136 above the window's bottom.
    assert_eq!(
        rest.place(Some((16.0, 136.0))),
        (Val::Px(16.0), Val::Px(144.0))
    );
    assert_eq!(
        rest.place(Some((336.0, 216.0))),
        (Val::Px(336.0), Val::Px(224.0))
    );
    // A modal foot 180 above the bottom raises the lane above it, and clears
    // whichever of the card or the foot stands higher.
    assert_eq!(
        rest.place_above(None, Some(180.0)),
        (Val::Px(16.0), Val::Px(188.0))
    );
    assert_eq!(
        rest.place_above(Some((16.0, 136.0)), Some(180.0)),
        (Val::Px(16.0), Val::Px(188.0))
    );
    assert_eq!(
        rest.place_above(Some((336.0, 216.0)), Some(180.0)),
        (Val::Px(336.0), Val::Px(224.0))
    );
}

/// The toast lanes standing.
fn toast_lanes(app: &mut App) -> usize {
    let mut lanes = app
        .world_mut()
        .query_filtered::<(), With<crate::notices::place::ToastLane>>();
    lanes.iter(app.world()).count()
}

/// The crosses of the cards drawn, oldest first.
fn crosses(app: &mut App) -> Vec<(u64, Entity)> {
    let mut drawn: Vec<(u64, Entity)> = app
        .world_mut()
        .query::<(Entity, &NoticePress)>()
        .iter(app.world())
        .filter_map(|(entity, press)| match press {
            NoticePress::Close(id) => Some((*id, entity)),
            _ => None,
        })
        .collect();
    drawn.sort_unstable();
    drawn
}

/// A press on a notice, taken by the kit's button as a real one is.
fn press_notice(app: &mut App, on: Entity) {
    let hit = bevy::picking::backend::HitData::new(Entity::PLACEHOLDER, 0.0, None, None);
    // Bevy's scrollbar and the report form hear every press and ask for these.
    app.init_resource::<UiScale>()
        .init_resource::<crate::settings::ClientSettings>();
    app.world_mut().trigger(aimed(
        on,
        crate::test_pointer::Press {
            button: PointerButton::Primary,
            hit: hit.clone(),
            count: 1,
        },
    ));
    app.world_mut().trigger(aimed(
        on,
        crate::test_pointer::Click {
            button: PointerButton::Primary,
            hit,
            duration: std::time::Duration::ZERO,
            count: 1,
        },
    ));
    app.update();
}

/// The newest of what the bell says as the last chair fills.
const TABLE_FULL: &str = "Your table is full";

/// Somebody sits down at the seated player's waiting table ("Lina#0031"),
/// which fills it: the bell rings twice, on one card about the one table.
fn lina_sits_down(app: &mut App) {
    let mut state = app.world_mut().resource_mut::<LobbyState>();
    let mut listing = GameListing {
        games: state.lobby.games().to_vec(),
        total: 1,
        ..GameListing::default()
    };
    listing.games[0].seats[3].taken = true;
    listing.games[0].seats[3].player = Some("Lina#0031".to_string());
    state.lobby.apply(LobbyEvent::Games(listing));
}

/// The owner's report of 22.10.2026: notifications that did not go away and
/// whose cross did not close them. The bell rings as the last chair of a
/// table fills, which is the moment its game starts; its toasts stood over
/// the whole game. Their lane is a root of its own, which the lobby's
/// teardown left, and what ages it and answers its cross runs only in the
/// lobby. Coming back, the old news stays away and new news shows.
#[test]
fn no_lobby_toast_stands_over_a_table() {
    let mut app = seated();
    lina_sits_down(&mut app);
    app.update();
    app.update();
    assert_eq!(toast_lanes(&mut app), 1, "the bell's news, on a card");
    assert!(
        labels(&mut app).iter().any(|l| l == TABLE_FULL),
        "{:?}",
        labels(&mut app)
    );

    phase(&mut app, DuelPhase::Playing);
    for _ in 0..3 {
        app.update();
    }
    assert_eq!(toast_lanes(&mut app), 0, "no lobby toast over the table");
    assert!(
        !labels(&mut app).iter().any(|l| l == TABLE_FULL),
        "and nothing it said"
    );

    phase(&mut app, DuelPhase::Closed);
    for _ in 0..3 {
        app.update();
    }
    assert_eq!(
        toast_lanes(&mut app),
        0,
        "back in the lobby, the news from before the game stays away"
    );
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .note_said("you left the table");
    app.update();
    assert_eq!(toast_lanes(&mut app), 1, "and new news shows");
}

/// A newer version stands under the bell, and its line opens Updates.
#[test]
fn the_bells_line_about_an_update_opens_updates() {
    use crate::update::{Shown, UpdateNotice};
    use baylee_client_core::notices::About;
    use baylee_client_core::settings_map::Section;
    let mut app = seated();
    app.insert_resource(UpdateNotice {
        shown: Some(Shown::Ready {
            version: "9.9.9".into(),
            page: "https://example.invalid/".into(),
        }),
        ..UpdateNotice::default()
    });
    app.update();
    press(&mut app, Press::Header(HeaderPress::Bell));
    let line = app
        .world_mut()
        .query::<(Entity, &NoticePress)>()
        .iter(app.world())
        .find_map(|(e, p)| (*p == NoticePress::Go(About::Update)).then_some(e))
        .expect("the update's line");
    press_notice(&mut app, line);
    let state = app.world().resource::<LobbyState>();
    assert!(state.settings.is_open());
    assert_eq!(state.settings_section(), Section::Updates);
    assert!(state.header_menu.is_none());
}

/// A status starts small in the lobby's mouth and with a capital on its toast,
/// and only the toast is changed: the lobby still has the words it was told.
#[test]
fn a_status_toast_starts_with_a_capital_and_the_lobby_keeps_its_words() {
    let mut app = seated();
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .note_said("signed in");
    app.update();
    app.update();
    let said = labels(&mut app);
    assert!(said.iter().any(|l| l == "Signed in"), "{said:?}");
    assert!(!said.iter().any(|l| l == "signed in"), "{said:?}");
    assert_eq!(
        app.world().resource::<LobbyState>().lobby.status(),
        "signed in"
    );
    let toasts = toast_lanes(&mut app);
    app.update();
    assert_eq!(toast_lanes(&mut app), toasts, "and it is not stood again");
}

/// The owner, 25.11.2026: no notification for what the player knows already,
/// such as having signed in or playing offline. The client's own lines in
/// `client_core::lobby::QUIET` stand no toast; a refusal still does, and so
/// does news.
#[test]
fn what_the_player_just_did_raises_no_toast() {
    let mut app = seated();
    let toasts = toast_lanes(&mut app);
    for quiet in [
        Phrase::SignedIn,
        Phrase::PlayingOffline,
        Phrase::ArrangingTable,
    ] {
        app.world_mut()
            .resource_mut::<LobbyState>()
            .lobby
            .tell(quiet, &[]);
        app.update();
        app.update();
        assert!(app.world().resource::<LobbyState>().lobby.status_quiet());
        assert_eq!(toast_lanes(&mut app), toasts, "{quiet:?} stood a toast");
    }
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .tell_refusal(Phrase::ChallengeLeaveTable, &[]);
    app.update();
    app.update();
    assert_eq!(toast_lanes(&mut app), 1, "a refusal is still said");
}

/// A toast's cross takes that toast away, and only that one; a status it
/// took away does not come back while the lobby still says it.
#[test]
fn a_toasts_cross_takes_that_toast_away() {
    let mut app = seated();
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .note_said("the house is warming up");
    app.update();
    lina_sits_down(&mut app);
    app.update();
    app.update();
    let drawn = crosses(&mut app);
    assert_eq!(
        drawn.len(),
        2,
        "the status, and the bell's news of one table: {drawn:?}"
    );
    assert!(
        labels(&mut app)
            .iter()
            .any(|l| l == "The house is warming up"),
        "the status stands before its cross is pressed"
    );
    press_notice(&mut app, drawn[0].1);
    // The old ink fades for 160 ms, but its targets go at once.
    assert_eq!(crosses(&mut app), [drawn[1]]);
    for _ in 0..11 {
        app.update();
    }
    let said = labels(&mut app);
    assert!(
        !said.iter().any(|l| l == "The house is warming up"),
        "the status is gone: {said:?}"
    );
    assert!(
        said.iter().any(|l| l == TABLE_FULL),
        "and the bell's card stands: {said:?}"
    );
    assert_eq!(
        crosses(&mut app).iter().map(|c| c.0).collect::<Vec<_>>(),
        [drawn[1].0],
        "visible text after dismissal: {said:?}"
    );
    for _ in 0..30 {
        app.update();
    }
    assert!(
        !labels(&mut app)
            .iter()
            .any(|l| l == "The house is warming up"),
        "a sentence the lobby still holds does not come back"
    );
}

/// The room scrolls under its header and says so with a bar aimed at its
/// scroller, where a seat's long list of decks is scrolled (report
/// 30.10.2026; the bar went with WP3's rebuild, b0dd3c480).
#[test]
fn the_room_scrolls_with_a_bar_aimed_at_it() {
    let mut app = seated();
    let room = app
        .world_mut()
        .query::<(Entity, &Scrollable)>()
        .iter(app.world())
        .find(|(_, s)| s.0 == List::Table)
        .map(|(entity, _)| entity)
        .expect("the room's scroller");
    let aimed = app
        .world_mut()
        .query::<&bevy::ui_widgets::Scrollbar>()
        .iter(app.world())
        .any(|bar| bar.target == room);
    assert!(aimed, "a bar is aimed at the room's scroller");
}

/// Exercise the real builder through its normal retained sections, with the
/// shipped fonts: contextual and shared header actions must remain reachable,
/// the wide account keeps its handle, and no version stands beside the brand.
#[test]
#[allow(clippy::too_many_lines)] // one walk through the builder's whole header
fn builder_header_keeps_contextual_actions_inside_the_shared_frame() {
    use crate::buildui::{Env, Layout};
    use crate::lobby::{
        BuildPress, HeaderPress, LibraryPress, LobbyState, Press, Scrolled, SettingsPress,
    };
    use crate::shellkit::controls::Kit;
    use crate::shellkit::header::HeaderSurface;
    use crate::shellkit::header::testing::{HANDLE, bounds, layout_app};
    use crate::shellkit::{ShellMetrics, TextSize, Viewport, px_fixed};

    let (mut app, fonts) = layout_app();
    let scrolled = Scrolled::default();
    for lang in [Lang::En, Lang::De] {
        for width in [1280.0, 1600.0, 1920.0] {
            let mut state = LobbyState::from_settings(crate::settings::ClientSettings::default());
            state.lobby.set_lang(lang);
            state.chat_header = Some(true);
            let _ = state
                .lobby
                .apply(baylee_client_core::lobby::LobbyEvent::LoggedIn {
                    token: "test-token".to_string(),
                    username: Some(HANDLE.to_string()),
                });
            let _ = state
                .lobby
                .apply(baylee_client_core::lobby::LobbyEvent::RoomList(None));
            state.lobby.set_me(baylee_client_core::lobby::strips::Me {
                handle: HANDLE.to_string(),
                guest: false,
            });
            for ch in "A long deck name that must yield to every navigation action".chars() {
                state.lobby.builder_mut().type_name(ch);
            }
            let m = ShellMetrics::of(Viewport::desktop(width, 800.0), TextSize::M);
            let prefs = baylee_client_core::prefs::Preferences::default();
            let env = Env {
                kit: Kit {
                    fonts: &fonts,
                    m,
                    language: lang,
                },
                state: &state,
                prefs: &prefs,
                scrolled: &scrolled,
                layout: Layout::of(m.frame, width),
                save_keys: Some("Cmd+S"),
            };
            let mut commands = app.world_mut().commands();
            let root = commands
                .spawn(Node {
                    width: px_fixed(width),
                    height: px_fixed(800.0),
                    flex_direction: FlexDirection::Column,
                    ..default()
                })
                .id();
            let _retained = crate::buildui::builder(&mut commands, root, &env, None, None);
            app.world_mut().flush();
            app.update();
            app.update();
            let header = app
                .world_mut()
                .query::<(Entity, &HeaderSurface)>()
                .iter(app.world())
                .find(|(_, surface)| !surface.0)
                .unwrap()
                .0;
            let frame = bounds(app.world(), header);
            let mut texts = app.world_mut().query::<&Text>();
            let drawn: Vec<_> = texts
                .iter(app.world())
                .map(|text| text.0.as_str())
                .collect();
            let (name, tag) = HANDLE.split_once('#').expect("a handle has a tag");
            let tag = format!("#{tag}");
            assert!(
                drawn.contains(&name) && drawn.contains(&tag.as_str()),
                "the wide account keeps its name and its tag"
            );
            assert!(
                drawn.iter().all(|text| *text != baylee_build::VERSION),
                "no version beside the builder's brand"
            );
            let mut previous = frame.min.x;
            for action in [
                Press::Build(BuildPress::CloseBuilder),
                Press::Build(BuildPress::OpenImport),
                Press::Build(BuildPress::OpenExport),
                Press::Library(LibraryPress::BrowseHistory),
                Press::Build(BuildPress::ToggleHeaderMenu),
                Press::Build(BuildPress::SaveDeck),
                Press::Settings(SettingsPress::OpenSettings),
                Press::Header(HeaderPress::Friends),
                Press::Header(HeaderPress::Bell),
                Press::Header(HeaderPress::Account),
            ] {
                let entity = app
                    .world_mut()
                    .query::<(Entity, &Press)>()
                    .iter(app.world())
                    .find(|(_, p)| **p == action)
                    .expect("contextual action is still available")
                    .0;
                let rect = bounds(app.world(), entity);
                assert!(
                    rect.min.x >= previous - 0.5,
                    "{lang:?} {width} {action:?}: overlap {rect:?}"
                );
                assert!(
                    rect.max.x <= frame.max.x + 0.5,
                    "{lang:?} {width} {action:?}: outside {rect:?}"
                );
                assert!(rect.height() >= m.hit - 0.5, "hit target stays usable");
                previous = rect.max.x;
            }
            app.world_mut().entity_mut(root).despawn();
        }
    }

    // Guest and Offline builder headers never leak unavailable Contacts/Friends actions.
    let mut guest_state = LobbyState::from_settings(crate::settings::ClientSettings::default());
    guest_state.chat_header = Some(true);
    let _ = guest_state.lobby.play_offline();
    let _ = guest_state
        .lobby
        .apply(baylee_client_core::lobby::LobbyEvent::RoomList(None));
    guest_state
        .lobby
        .set_me(baylee_client_core::lobby::strips::Me {
            handle: "Guest#0001".to_string(),
            guest: true,
        });
    let m = ShellMetrics::of(Viewport::desktop(1280.0, 800.0), TextSize::M);
    let prefs = baylee_client_core::prefs::Preferences::default();
    let env = Env {
        kit: Kit {
            fonts: &fonts,
            m,
            language: baylee_client_core::Lang::En,
        },
        state: &guest_state,
        prefs: &prefs,
        scrolled: &scrolled,
        layout: Layout::of(m.frame, 1280.0),
        save_keys: None,
    };
    let mut commands = app.world_mut().commands();
    let root = commands
        .spawn(Node {
            width: px_fixed(1280.0),
            height: px_fixed(800.0),
            flex_direction: FlexDirection::Column,
            ..default()
        })
        .id();
    let _retained = crate::buildui::builder(&mut commands, root, &env, None, None);
    app.world_mut().flush();
    assert!(
        app.world_mut()
            .query::<&Press>()
            .iter(app.world())
            .all(|p| *p != Press::Header(HeaderPress::Friends)),
        "Guest builder header must not leak unavailable Friends/Contacts button"
    );
    app.world_mut().entity_mut(root).despawn();
}
