//! The way back to the table, from every page and by every control that offers
//! it (owner, 24.12.2026: "Zurück zum Tisch funktioniert nicht immer"). Each
//! ends at the table, whatever lay over it, and none is a press that does
//! nothing.

use super::front_keys::press_key;
#[allow(clippy::wildcard_imports)]
use super::*;
use crate::lobby::header::{HeaderMenu, HeaderPress};
use crate::lobby::home;
use crate::lobby::over::{Goes, OVER};
use crate::lobby::play::StepPage;
use baylee_client_core::lobby::{GameSeat, GameSummary};
use bevy::window::PrimaryWindow;

/// How the player belongs to the table.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum At {
    /// In its waiting room, with the chair's ticket.
    Room,
    /// In its waiting room, by a chair this client holds no ticket for: it
    /// was started again, or the ticket was refused once.
    Chair,
    /// In the game that is being played.
    Game,
}

/// What can lie over it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Page {
    Home,
    Step,
    StepHouse,
    StepUnfolded,
    Searched,
    Book,
    Decks,
    DeckPreview,
    Replays,
    Ranked,
    Challenges,
    Tower,
    Gateways,
    Draft,
    Settings,
    History,
    Bans,
    Builder,
    About,
    Memorial,
    MenuGateway,
    MenuBell,
    MenuAccount,
    MenuSort,
    MenuLanguages,
    CreateSheet,
    DeckPicker,
    TableRules,
    Lan,
    Community,
    Giving,
    ProfileSheet,
    DeletingAccount,
    Confirmation,
    TowerConfirmation,
    TowerStarter,
    ChairSheet,
    RoomSheet,
}

pub(super) const PAGES: [Page; 38] = [
    Page::Home,
    Page::Step,
    Page::StepHouse,
    Page::StepUnfolded,
    Page::Searched,
    Page::Book,
    Page::Decks,
    Page::DeckPreview,
    Page::Replays,
    Page::Ranked,
    Page::Challenges,
    Page::Tower,
    Page::Gateways,
    Page::Draft,
    Page::Settings,
    Page::History,
    Page::Bans,
    Page::Builder,
    Page::About,
    Page::Memorial,
    Page::MenuGateway,
    Page::MenuBell,
    Page::MenuAccount,
    Page::MenuSort,
    Page::MenuLanguages,
    Page::CreateSheet,
    Page::DeckPicker,
    Page::TableRules,
    Page::Lan,
    Page::Community,
    Page::Giving,
    Page::ProfileSheet,
    Page::DeletingAccount,
    Page::Confirmation,
    Page::TowerConfirmation,
    Page::TowerStarter,
    Page::ChairSheet,
    Page::RoomSheet,
];

/// A way back.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Way {
    /// The strip, the phone's pill, the brass tab, the thing on the lobby's
    /// painting, the book's line, the bell's card.
    Header,
    /// The line on the note of open tables, and the row of the list.
    Row,
    /// `r`.
    Key,
}

fn table(at: At) -> GameSummary {
    let seat = |n: u32, who: &str, you: bool| GameSeat {
        seat: n,
        taken: true,
        player: Some(who.to_owned()),
        you,
        ..GameSeat::default()
    };
    GameSummary {
        id: "pod".to_owned(),
        name: "Thursday pod".to_owned(),
        host: Some("Maik#0012".to_owned()),
        state: if at == At::Game { "playing" } else { "waiting" }.to_owned(),
        seats: vec![seat(0, "Maik#0012", false), seat(1, "me#0007", true)],
        ..GameSummary::default()
    }
}

fn ticket() -> SeatHandover {
    SeatHandover {
        game_id: "pod".to_owned(),
        seat: 1,
        seat_token: "st".to_owned(),
        local: false,
    }
}

fn state(app: &App) -> &LobbyState {
    app.world().resource::<LobbyState>()
}

fn state_mut(app: &mut App) -> Mut<'_, LobbyState> {
    app.world_mut().resource_mut::<LobbyState>()
}

/// A lobby in this window, at the table in this way, at a gateway that hands
/// a chair's ticket out again when it is asked.
pub(super) fn lobby(at: At, size: (f32, f32)) -> App {
    let mut app = headless();
    app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
        std::time::Duration::from_millis(16),
    ));
    let mut window = Window::default();
    window.resolution.set(size.0, size.1);
    app.world_mut().spawn((window, PrimaryWindow));
    let film = app.world_mut().spawn(Node::default()).id();
    home::scene::stage(&mut app.world_mut().commands(), film);
    app.world_mut().flush();
    stocked(&mut app);
    {
        let mut state = state_mut(&mut app);
        state.server = Some(Box::new(move |request| match request {
            LobbyRequest::TakeSeat { .. } => LobbyEvent::Seated(ticket()),
            _ => LobbyEvent::Games(GameListing::of(vec![table(at)])),
        }));
        state
            .lobby
            .apply(LobbyEvent::Games(GameListing::of(vec![table(at)])));
        if at == At::Room {
            state.lobby.apply(LobbyEvent::Seated(ticket()));
            state
                .lobby
                .apply(LobbyEvent::Games(GameListing::of(vec![table(at)])));
        }
    }
    settle(&mut app);
    app.update();
    app
}

/// Presses a control that this window may not have drawn.
fn pretend(app: &mut App, press: Press) {
    let control = app.world_mut().spawn(press).id();
    tap(app, control);
    app.update();
    app.world_mut().entity_mut(control).despawn();
}

/// Goes to a page as its own control does.
pub(super) fn go(app: &mut App, page: Page) {
    {
        let mut state = state_mut(app);
        let state = &mut *state;
        if state.lobby.awaiting().is_some()
            && !matches!(
                page,
                Page::Settings | Page::History | Page::Bans | Page::Builder
            )
        {
            state.room_away = true;
        }
        match page {
            Page::Home | Page::Draft => state.hub = Hub::Play,
            Page::Step => state.hub = Hub::Tables,
            Page::StepHouse => {
                state.hub = Hub::Tables;
                state.play.page = StepPage::House;
            }
            Page::StepUnfolded => {
                state.hub = Hub::Tables;
                state.play.unfolded = true;
            }
            Page::Searched => {
                // Another table's name: the player's own is not in the list.
                state.hub = Hub::Tables;
                state.play.unfolded = true;
                state.lobby.set_field(Field::Search, "elsewhere");
                state
                    .lobby
                    .apply(LobbyEvent::Games(GameListing::of(Vec::new())));
            }
            Page::Book => {
                state.read_book(Chapter::Overview);
            }
            Page::Decks => state.read_book(Chapter::Decks),
            Page::DeckPreview => {
                state.read_book(Chapter::Decks);
                state.decks.preview = Some(0);
            }
            Page::Replays => state.read_book(Chapter::Games),
            Page::Ranked => state.hub = Hub::Ranked,
            Page::Challenges => state.hub = Hub::Challenges,
            Page::Tower => {
                state.hub = Hub::Challenges;
                state.echoes.opened = true;
            }
            Page::Gateways => state.hub = Hub::Gateways,
            Page::Settings => state.settings = SettingsPane::Open,
            Page::History => {
                let _ = state.lobby.browse_deck_history("d1");
            }
            Page::Bans => state.lobby.open_bans("commander"),
            Page::Builder => {
                let _ = state.lobby.build_deck();
            }
            Page::About => state.about_open = true,
            Page::Memorial => state.memorial.open = true,
            _ => lay_over(state, page),
        }
    }
    if page == Page::Draft {
        pretend(app, Press::Draft(crate::lobby::drafting::Action::Open));
    }
    for _ in 0..3 {
        app.update();
    }
}

/// A menu or a sheet over the page it belongs to.
fn lay_over(state: &mut LobbyState, page: Page) {
    match page {
        Page::MenuGateway => state.header_menu = Some(HeaderMenu::Gateway),
        Page::MenuBell => state.header_menu = Some(HeaderMenu::Bell),
        Page::MenuAccount => state.header_menu = Some(HeaderMenu::Account),
        Page::MenuSort => {
            state.read_book(Chapter::Decks);
            state.menu = Some(crate::lobby::menus::ShellMenu::TableSort);
        }
        Page::MenuLanguages => state.front_menu = true,
        Page::CreateSheet => {
            state.hub = Hub::Tables;
            state.play.sheet = Some((
                baylee_client_core::lobby::play::TableDraft::default(),
                false,
            ));
        }
        Page::DeckPicker => {
            state.hub = Hub::Tables;
            state.play.picker = true;
        }
        Page::TableRules => state.lists_sheet = true,
        Page::Lan => state.lan.open = true,
        Page::Community => {
            state.community_dialog = Some(crate::lobby::front::CommunityKind::GitHub);
        }
        Page::Giving => state.giving.open = true,
        Page::ProfileSheet => {
            state.settings = SettingsPane::Open;
            state.settings_view.profile_sheet = true;
        }
        Page::DeletingAccount => {
            state.settings = SettingsPane::Open;
            state.lobby.ask_to_delete_account();
        }
        Page::Confirmation => {
            state.confirmation = Some(crate::lobby::confirm::Destructive::SignOutGuest {
                to_gateways: false,
                then: None,
            });
        }
        Page::TowerConfirmation => {
            state.hub = Hub::Challenges;
            state.echoes.opened = true;
            state.echoes.confirmation = Some(crate::lobby::echoes::Confirmation::Listing(1));
        }
        Page::TowerStarter => {
            state.hub = Hub::Challenges;
            state.echoes.opened = true;
            state.echoes.starter_preview = Some((uuid::Uuid::nil(), 0));
        }
        Page::ChairSheet => state.chair_sheet = Some(1),
        Page::RoomSheet => state.room_setup_seat = Some(1),
        _ => unreachable!("{page:?} is no sheet"),
    }
}

/// What lies over the table, by name.
fn up(state: &LobbyState) -> Vec<&'static str> {
    OVER.iter()
        .filter(|over| (over.up)(state))
        .map(|over| over.name)
        .collect()
}

/// Why this is not the table, or nothing when it is.
fn missed(app: &mut App, at: At) -> Option<String> {
    let there = {
        let state = state(app);
        match at {
            At::Game => {
                matches!(state.lobby.screen(), Screen::Seated(seat) if seat.game_id == "pod")
            }
            At::Room | At::Chair => {
                state
                    .lobby
                    .awaiting()
                    .is_some_and(|seat| seat.game_id == "pod")
                    && matches!(state.lobby.screen(), Screen::Table)
                    && !state.room_away
            }
        }
    };
    let over = up(state(app));
    let room = at == At::Game || presses(app).contains(&Press::Room(RoomPress::LeaveTable(0)));
    if there && over.is_empty() && room {
        return None;
    }
    let state = state(app);
    Some(format!(
        "screen {}, ticket {}, away {}, hub {:?}, over it {over:?}, room drawn {room}",
        match state.lobby.screen() {
            Screen::Build => "builder",
            Screen::Table => "lobby",
            Screen::Seated(_) => "table",
            _ => "other",
        },
        state.lobby.awaiting().is_some(),
        state.room_away,
        state.hub,
    ))
}

/// The ways a page offers.
fn ways(app: &mut App) -> Vec<Way> {
    let drawn = presses(app);
    let mut ways = Vec::new();
    if drawn.contains(&Press::Header(HeaderPress::Return)) {
        ways.push(Way::Header);
    }
    if drawn.contains(&Press::Play(PlayPress::Return)) {
        ways.push(Way::Row);
    }
    // A sheet, a menu and a box being typed in keep the keys to themselves.
    let stack = crate::lobby::shortcuts::stack_of(state(app)).stack;
    if !stack.modal && !stack.menu && !stack.field {
        ways.push(Way::Key);
    }
    ways
}

fn take(app: &mut App, way: Way) {
    match way {
        Way::Header => press(app, Press::Header(HeaderPress::Return)),
        Way::Row => press(app, Press::Play(PlayPress::Return)),
        Way::Key => press_key(app, KeyCode::KeyR, Key::Character("r".into()), &[]),
    }
    for _ in 0..8 {
        app.update();
    }
}

pub(super) const DESKTOP: (f32, f32) = (1600.0, 900.0);
pub(super) const PHONE: (f32, f32) = (844.0, 390.0);

/// Goes to every page and back again. A lobby costs half a second, so each
/// page is left by one of its ways, in turn: they are all one function
/// ([`crate::lobby::over::back`]).
fn walk(at: At, sizes: &[(f32, f32)]) {
    let mut wrong = Vec::new();
    for (turn, &size) in sizes.iter().enumerate() {
        for (n, page) in PAGES.into_iter().enumerate() {
            let mut app = lobby(at, size);
            go(&mut app, page);
            let ways = ways(&mut app);
            let Some(&way) = ways.get((n + turn) % ways.len().max(1)) else {
                // The builder fills the window, and what is read in the room
                // lies over the room: both have their own way out.
                let own = page == Page::Builder
                    || at == At::Room && matches!(page, Page::History | Page::Bans);
                if !own {
                    wrong.push(format!("{page:?} {size:?} has no way back"));
                }
                continue;
            };
            take(&mut app, way);
            if let Some(why) = missed(&mut app, at) {
                wrong.push(format!("{page:?} {size:?} by {way:?}: {why}"));
            }
        }
    }
    let list = wrong.join("\n");
    assert!(wrong.is_empty(), "{} dead ways:\n{list}", wrong.len());
}

#[test]
fn every_page_leads_back_to_the_room() {
    walk(At::Room, &[DESKTOP, PHONE]);
}

/// A chair this client has no ticket for.
#[test]
fn every_page_leads_back_to_the_chair() {
    walk(At::Chair, &[DESKTOP]);
}

#[test]
fn every_page_leads_back_to_the_game() {
    walk(At::Game, &[PHONE]);
}

/// Whatever is entered in the list is gone to above, but for three sheets that
/// need a server's answer to open. Their pages are walked, and they go with
/// them.
#[test]
fn the_walk_misses_nothing_that_can_lie_over_the_table() {
    let mut seen = std::collections::BTreeSet::new();
    for page in PAGES {
        // The room's sheets need a room.
        let mut app = lobby(At::Room, DESKTOP);
        go(&mut app, page);
        seen.extend(up(state(&app)));
    }
    let missed: Vec<_> = OVER
        .iter()
        .filter(|over| over.goes != Goes::Never)
        .map(|over| over.name)
        .filter(|name| {
            !matches!(
                *name,
                "draft_sheet" | "ranked_deck_picker" | "tower_starter_preview"
            )
        })
        .filter(|name| !seen.contains(name))
        .collect();
    assert!(missed.is_empty(), "no page in this file opens {missed:?}");
}

/// The lobby waits for an answer: the press is kept until it is there.
#[test]
fn a_busy_lobby_keeps_the_way_back() {
    let mut wrong = Vec::new();
    for at in [At::Room, At::Chair, At::Game] {
        let mut app = lobby(at, DESKTOP);
        go(&mut app, Page::Home);
        // The list is read again, and the gateway takes its time.
        state_mut(&mut app).server = None;
        let _ = state_mut(&mut app).lobby.refresh();
        assert!(state(&app).lobby.busy());
        press(&mut app, Press::Header(HeaderPress::Return));
        {
            let mut state = state_mut(&mut app);
            state.server = Some(Box::new(move |request| match request {
                LobbyRequest::TakeSeat { .. } => LobbyEvent::Seated(ticket()),
                _ => LobbyEvent::Games(GameListing::of(vec![table(at)])),
            }));
            let _ = state
                .lobby
                .apply(LobbyEvent::Games(GameListing::of(vec![table(at)])));
        }
        for _ in 0..8 {
            app.update();
        }
        stand(&mut app);
        if let Some(why) = missed(&mut app, at) {
            wrong.push(format!("{at:?}: {why}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The button goes down on the table's row, the list comes in and draws it
/// anew, and it comes up over the control that stands there now, also while
/// the lobby waits for an answer. The redraw makes a click of that release and
/// the wait keeps it, and still it is one press: the chair is asked for once.
#[test]
fn a_press_through_a_redraw_takes_the_way_back_once() {
    use crate::ui_button::testing;
    use bevy::picking::pointer::{PointerAction, PointerId};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    let down = PointerAction::Press(PointerButton::Primary);
    let up = PointerAction::Release(PointerButton::Primary);
    let back = Press::Play(PlayPress::Return);
    for (at, busy) in [
        (At::Chair, false),
        (At::Chair, true),
        (At::Game, false),
        (At::Game, true),
    ] {
        let taken = Arc::new(AtomicUsize::new(0));
        let answer = |app: &mut App| {
            let taken = taken.clone();
            state_mut(app).server = Some(Box::new(move |request| match request {
                LobbyRequest::TakeSeat { .. } => {
                    taken.fetch_add(1, Ordering::Relaxed);
                    LobbyEvent::Seated(ticket())
                }
                _ => LobbyEvent::Games(GameListing::of(vec![table(at)])),
            }));
        };
        let mut app = lobby(at, DESKTOP);
        // What the report sheet's observer of every click asks for.
        app.insert_resource(crate::settings::ClientSettings::default());
        testing::install(&mut app);
        go(&mut app, Page::StepUnfolded);
        answer(&mut app);
        let old = press_target(&mut app, back);
        testing::frame(&mut app, PointerId::Mouse, Some(old), &[down]);
        let mut renamed = table(at);
        renamed.name = "Friday pod".to_owned();
        let _ = state_mut(&mut app)
            .lobby
            .apply(LobbyEvent::Games(GameListing::of(vec![renamed])));
        app.update();
        let again = press_target(&mut app, back);
        assert_ne!(again, old, "{at:?}: the page was drawn anew");
        if busy {
            state_mut(&mut app).server = None;
            let _ = state_mut(&mut app).lobby.refresh();
            assert!(state(&app).lobby.busy());
        }
        testing::frame(&mut app, PointerId::Mouse, Some(again), &[up]);
        if busy {
            assert_eq!(taken.load(Ordering::Relaxed), 0, "{at:?}: it waits");
            answer(&mut app);
            let _ = state_mut(&mut app)
                .lobby
                .apply(LobbyEvent::Games(GameListing::of(vec![table(at)])));
        }
        for _ in 0..8 {
            app.update();
        }
        assert_eq!(missed(&mut app, at), None, "{at:?}, busy {busy}");
        assert_eq!(taken.load(Ordering::Relaxed), 1, "{at:?}, busy {busy}");
    }
}

/// While it waits, the player may do something else, and is left there.
#[test]
fn another_press_takes_a_waiting_way_back_off_again() {
    let mut app = lobby(At::Game, DESKTOP);
    state_mut(&mut app).server = None;
    let _ = state_mut(&mut app).lobby.refresh();
    press(&mut app, Press::Header(HeaderPress::Return));
    pretend(
        &mut app,
        Press::Hub(HubPress::Book(crate::lobby::home::BookPress::Chapter(
            Chapter::Decks,
        ))),
    );
    let _ = state_mut(&mut app)
        .lobby
        .apply(LobbyEvent::Games(GameListing::of(vec![table(At::Game)])));
    for _ in 0..8 {
        app.update();
    }
    assert!(state(&app).reads(Chapter::Decks));
    assert_eq!(state(&app).lobby.screen(), &Screen::Table);
}

/// The game ended while the press waited: it says so and ends there.
#[test]
fn a_table_that_is_gone_by_then_is_said_to_be() {
    let mut app = lobby(At::Game, DESKTOP);
    state_mut(&mut app).server = None;
    let _ = state_mut(&mut app).lobby.refresh();
    press(&mut app, Press::Header(HeaderPress::Return));
    let _ = state_mut(&mut app)
        .lobby
        .apply(LobbyEvent::Games(GameListing::of(Vec::new())));
    for _ in 0..8 {
        app.update();
    }
    let state = state(&app);
    assert_eq!(
        state.lobby.status(),
        Phrase::ReturnTableGone.text(state.lobby.lang())
    );
    assert_eq!(state.returning, crate::lobby::over::Returning::No);
}

/// An administrator closed the table while the press waited: the reason is
/// said, and nothing on top of it.
#[test]
fn a_closed_table_shows_its_reason_alone() {
    let mut app = lobby(At::Chair, DESKTOP);
    state_mut(&mut app).server = None;
    let _ = state_mut(&mut app).lobby.refresh();
    press(&mut app, Press::Header(HeaderPress::Return));
    let own = state(&app).lobby.games()[0].clone();
    let mut list = GameListing::of(Vec::new());
    list.closed = vec![baylee_client_core::lobby::ClosedTable {
        id: own.id.clone(),
        name: own.name.clone(),
        reason: "maintenance".to_owned(),
    }];
    let _ = state_mut(&mut app).lobby.apply(LobbyEvent::Games(list));
    for _ in 0..8 {
        app.update();
    }
    let state = state(&app);
    let table = baylee_client_core::lobby::strips::table_name(&own, state.lobby.lang());
    assert_eq!(
        state.lobby.status(),
        Phrase::TableClosedByAdmin.fill(state.lobby.lang(), &[&table, "maintenance"])
    );
    assert_eq!(state.returning, crate::lobby::over::Returning::No);
}

/// The gateway no longer knows the table whose chair is asked for: `404`
/// with a body, for a chair of old and for one kept for the next game. The
/// strip goes with the notice, and the list is asked for again.
#[test]
fn a_chair_the_gateway_no_longer_knows_is_said_to_be_gone() {
    for kept in [false, true] {
        let mut app = lobby(At::Chair, DESKTOP);
        let mut state = state_mut(&mut app);
        let lobby = &mut state.lobby;
        let mut own = table(At::Chair);
        own.rematch = kept;
        let game = own.id.clone();
        lobby.apply(LobbyEvent::Games(GameListing::of(vec![own])));
        let request = lobby.return_to_game(&game).expect("a request");
        assert_eq!(matches!(request, LobbyRequest::Rematch { .. }), kept);
        let (_, expect) = build("http://gw", Some("tok"), "en", request);
        let answer = ehttp::Response {
            url: "http://gw/".into(),
            ok: false,
            status: 404,
            status_text: String::new(),
            headers: ehttp::Headers::default(),
            bytes: br#"{"error":"no such game"}"#.to_vec(),
        };
        let Reply::Event(event) = refused_reply(&answer, &expect, true, lobby.lang()) else {
            panic!("kept {kept}: another answer");
        };
        let next = lobby.apply(event);
        assert!(
            matches!(next, Some(LobbyRequest::ListGames(_))),
            "kept {kept}"
        );
        lobby.apply(LobbyEvent::Games(GameListing::of(Vec::new())));
        assert_eq!(lobby.status(), Phrase::ReturnTableGone.text(lobby.lang()));
        assert!(
            baylee_client_core::lobby::strips::strip(lobby).is_none(),
            "kept {kept}"
        );
    }
}

#[test]
fn signing_out_asks_before_leaving_a_table_or_unsaved_deck() {
    for building in [false, true] {
        let mut app = lobby(At::Room, DESKTOP);
        if building {
            go(&mut app, Page::Builder);
            state_mut(&mut app).lobby.builder_mut().set_name("Unsaved");
        }
        go(&mut app, Page::Settings);
        pretend(&mut app, Press::Hub(HubPress::SignOut));
        assert!(state(&app).confirmation.is_some());
        pretend(&mut app, Press::Shared(SharedPress::CancelDestructive));
        assert!(state(&app).can_play_online());
        assert!(state(&app).settings_open());
        pretend(&mut app, Press::Hub(HubPress::SignOut));
        pretend(&mut app, Press::Shared(SharedPress::ConfirmDestructive));
        assert!(!state(&app).can_play_online());
        assert!(!state(&app).settings_open());
    }
}

/// The builder asks about unsaved changes. "Discard" goes on to the table,
/// "keep editing" stays.
#[test]
fn the_builders_question_stands_on_the_way_back() {
    for (answer, goes) in [
        (BuildPress::DiscardAndLeave, true),
        (BuildPress::KeepEditing, false),
    ] {
        let mut app = lobby(At::Game, DESKTOP);
        go(&mut app, Page::Builder);
        state_mut(&mut app).lobby.builder_mut().set_name("Unsaved");
        app.update();
        pretend(&mut app, Press::Header(HeaderPress::Return));
        assert!(state(&app).confirm_leave, "it asks first");
        pretend(&mut app, Press::Build(answer));
        for _ in 0..8 {
            app.update();
        }
        let there = missed(&mut app, At::Game).is_none();
        assert_eq!(there, goes, "after {answer:?}");
        assert!(!state(&app).confirm_leave);
    }
}

/// After a game somebody else pressed "play again" first. The chair kept for
/// this player has no ticket to ask back; it is taken by playing again, and
/// the strip calls it that.
#[test]
fn a_chair_kept_for_the_next_game_is_taken() {
    let mut next = table(At::Chair);
    next.rematch = true;
    let mut app = lobby(At::Chair, DESKTOP);
    {
        let listed = next.clone();
        let mut state = state_mut(&mut app);
        state.server = Some(Box::new(move |request| match request {
            LobbyRequest::Rematch { .. } => LobbyEvent::Seated(ticket()),
            LobbyRequest::TakeSeat { .. } => LobbyEvent::Failed("not claimed".to_owned()),
            _ => LobbyEvent::Games(GameListing::of(vec![listed.clone()])),
        }));
        state
            .lobby
            .apply(LobbyEvent::Games(GameListing::of(vec![next])));
    }
    app.update();
    let lang = state(&app).lobby.lang();
    let offered = Phrase::PlayAgain.text(lang);
    let mut texts = app.world_mut().query::<&Text>();
    let said: Vec<_> = texts.iter(app.world()).map(|text| text.0.clone()).collect();
    assert!(said.iter().any(|text| text == offered), "{said:?}");
    press(&mut app, Press::Header(HeaderPress::Return));
    for _ in 0..8 {
        app.update();
    }
    assert_eq!(missed(&mut app, At::Room), None);
}
