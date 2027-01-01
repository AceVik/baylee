//! The administration, headless: what opens and closes it, who sees which part,
//! what it asks before something is done, and that a new answer draws again
//! only what changed.

mod input;
mod layout;
mod rich;

use super::*;
use crate::hud::UiFonts;
use crate::shellkit::focus::{Stop, TabOrder};
use crate::ui_button::testing;
use baylee_client_core::i18n::Phrase;
use baylee_client_core::manage::asks::Order;
use baylee_client_core::manage::desk::Detail;
use baylee_client_core::manage::desk::orders::{Deed, Intent};
use baylee_client_core::manage::desk::section::{Section, Side};
use baylee_client_core::manage::desk::wanted::Answered;
use baylee_client_core::manage::made_up::stand;
use baylee_client_core::manage::{Kind, Stage};
use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input_focus::InputFocus;

#[test]
fn gateway_order_seeds_open_the_expected_dialog() {
    use baylee_client_core::manage::desk::own::Own;
    for (spec, action) in [
        ("players open ask", "tell"),
        ("players open ask3", "sign_out"),
        ("players open ask4", "delete"),
        ("settings ask", "mode"),
        ("settings ask2", "drop"),
        ("settings unplanned ask3", "plan"),
        ("tables open ask3", "stop"),
    ] {
        let mut page = Page::default();
        seed::page(&mut page, 40, spec);
        let asked = &page.desk.asked().unwrap_or_else(|| panic!("{spec}")).intent;
        let what = match asked {
            Intent::Own(Own::Tell { .. }) => "tell",
            Intent::Own(Own::SignOut { .. }) => "sign_out",
            Intent::Own(Own::Delete { .. }) => "delete",
            Intent::Own(Own::SignIn(_)) => "mode",
            Intent::Own(Own::DropPlan(_)) => "drop",
            Intent::Own(Own::Plan { .. }) => "plan",
            Intent::Own(Own::Stop { .. }) => "stop",
            _ => panic!("{spec} opens {asked:?}"),
        };
        assert_eq!(action, what, "{spec}");
    }
}

fn app() -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_message::<Activated>()
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<InputFocus>()
        .init_resource::<UiFonts>()
        .init_resource::<Assets<Image>>()
        .init_resource::<Right>()
        .init_resource::<LobbyState>();
    crate::ui_button::install(&mut app);
    testing::install(&mut app);
    app.init_resource::<writing::Writing>()
        .init_resource::<Page>()
        .add_systems(
            Update,
            (
                act.before(FocusSystems),
                typed.after(FocusSystems),
                hear,
                ask,
                draw::draw,
                code::update,
                picture::update,
                picture::position,
                question::draw,
            )
                .chain(),
        );
    app
}

/// Stands the page over a made-up gateway (`seed::page`).
fn stood(app: &mut App, spec: &str) {
    seed::page(&mut app.world_mut().resource_mut::<Page>(), 30, spec);
    app.update();
    app.update();
}

fn page(app: &App) -> &Page {
    app.world().resource::<Page>()
}

#[test]
fn closing_removes_report_words_and_discards_late_replies() {
    let mut app = app();
    stood(&mut app, "reports open");
    let wanted = page(&app)
        .sheet()
        .unwrap()
        .wants
        .iter()
        .find(|q| {
            matches!(
                q,
                Wanted::Central(baylee_client_core::manage::desk::wanted::AtCentral::Read(_))
            )
        })
        .unwrap()
        .clone();
    assert!(says(&mut app, "album"));
    app.world_mut().resource_mut::<Page>().close();
    app.update();
    assert!(!says(&mut app, "album"));
    assert!(page(&app).worker.is_none());
    assert!(page(&app).desk.answers().of(&wanted).is_none());
    assert!(page(&app).sheet().is_none());
}

fn texts(app: &mut App) -> Vec<(Entity, String)> {
    let world = app.world_mut();
    let mut all: Vec<_> = world
        .query::<(Entity, &Text)>()
        .iter(world)
        .map(|(entity, text)| (entity, text.0.clone()))
        .collect();
    all.sort_unstable();
    all
}

fn says(app: &mut App, words: &str) -> bool {
    texts(app).iter().any(|(_, text)| text.contains(words))
}

fn escape(app: &mut App) {
    for state in [ButtonState::Pressed, ButtonState::Released] {
        app.world_mut().write_message(KeyboardInput {
            key_code: KeyCode::Escape,
            logical_key: Key::Escape,
            state,
            text: None,
            repeat: false,
            window: Entity::PLACEHOLDER,
        });
        app.update();
    }
}

/// A pointer's press on the control that does `wanted`.
fn presses(app: &mut App, wanted: &Action) {
    let world = app.world_mut();
    let at = world
        .query::<(Entity, &Action)>()
        .iter(world)
        .find(|(_, action)| *action == wanted)
        .map_or_else(|| panic!("{wanted:?} is on screen"), |(entity, _)| entity);
    testing::click(app, at);
    app.update();
    app.update();
}

fn does(app: &mut App, act: Act) {
    presses(app, &Action::Do(act));
}

fn offers(app: &mut App, wanted: &Act) -> bool {
    let world = app.world_mut();
    world
        .query::<&Action>()
        .iter(world)
        .any(|action| matches!(action, Action::Do(act) if act == wanted))
}

fn writes(app: &mut App, which: Field, text: &str) {
    let world = app.world_mut();
    if let Field::Line(line) = which {
        world.resource_scope(|world, mut page: Mut<Page>| {
            let mut writing = world.resource_mut::<writing::Writing>();
            writing.fill(line.into(), text, &mut page);
        });
    }
    for (mut field, at) in world.query::<(&mut ShellField, &Field)>().iter_mut(world) {
        if *at == which {
            field.value = text.to_owned();
        }
    }
    app.update();
    app.update();
}

/// What stands in a line of the question.
fn written(app: &App, line: usize) -> &str {
    app.world().resource::<writing::Writing>().text(line)
}

fn close() -> Act {
    Act::Ask(Intent::Close {
        game: "game-0".into(),
        name: "Forest night".into(),
        kind: Kind::Room,
        stage: Stage::Playing,
    })
}

#[test]
fn a_controller_can_focus_the_search_and_leave_a_question_alone() {
    use crate::pad::PadAsks;
    use crate::shellkit::focus::FocusReport;
    use baylee_client_core::padmap::Ask as Button;
    use bevy::input_focus::InputFocusVisible;

    let mut app = app();
    app.init_resource::<InputFocusVisible>()
        .insert_resource(FocusReport {
            table: Some(stops::PAGE.name),
            ..default()
        })
        .insert_resource(PadAsks {
            shell: vec![Button::Lead(None)],
            ..default()
        })
        .add_systems(Update, keys::shortcuts.before(act));
    stood(&mut app, "tables");
    let search = app.world().resource::<InputFocus>().get().expect("search");
    assert_eq!(app.world().get::<Field>(search), Some(&Field::Find));
    assert!(app.world().resource::<InputFocusVisible>().0);
    app.world_mut().resource_mut::<InputFocus>().clear();
    does(&mut app, Act::Open(Detail::Table("game-0".into())));
    let order = {
        let world = app.world_mut();
        world
            .query::<&Action>()
            .iter(world)
            .find(|a| matches!(a, Action::Do(Act::Ask(Intent::Close { .. }))))
            .cloned()
            .expect("the running game can be ended")
    };
    presses(&mut app, &order);
    assert!(page(&app).asks_something());
    let focus = app.world().resource::<InputFocus>().get().expect("reason");
    assert_eq!(app.world().get::<Field>(focus), Some(&Field::Line(0)));
}

#[test]
fn an_account_sees_the_sections_of_its_rights_and_no_other() {
    let mut app = app();
    stood(&mut app, "overview");
    assert!(says(&mut app, "Baylee Test Gateway"));
    for section in Section::ALL {
        assert!(offers(&mut app, &Act::Section(section)), "{section:?}");
    }
    // Somebody the gateway's owner appointed sees nothing of Central's.
    stood(&mut app, "overview gateway");
    for section in Section::ALL {
        let own = section.side() == baylee_client_core::manage::desk::section::Side::Gateway;
        assert_eq!(offers(&mut app, &Act::Section(section)), own, "{section:?}");
    }
}

/// Folded the list is its icons alone.
#[test]
fn no_two_sections_of_a_side_have_the_same_icon() {
    use baylee_client_core::manage::desk::section::Side;
    for side in [Side::Gateway, Side::Central] {
        let of_side = || Section::ALL.into_iter().filter(|of| of.side() == side);
        let icons: std::collections::BTreeSet<char> = of_side().map(draw::icon).collect();
        assert_eq!(icons.len(), of_side().count(), "{side:?}");
    }
}

#[test]
fn a_new_answer_draws_again_only_the_row_that_changed() {
    let mut app = app();
    stood(&mut app, "tables");
    let before = texts(&mut app);
    {
        let mut page = app.world_mut().resource_mut::<Page>();
        let Ok(Answered::Live(mut live)) = stand::MadeUp {
            players: 30,
            ..stand::MadeUp::default()
        }
        .answer(&Wanted::Live) else {
            panic!("the tables");
        };
        let table = live.tables.iter_mut().find(|table| table.id == "game-0");
        table.expect("a table").name = "A new name".into();
        page.desk.take(&Wanted::Live, Ok(Answered::Live(live)), 0.5);
    }
    app.update();
    let after = texts(&mut app);
    assert!(says(&mut app, "A new name"));
    let stays = before.iter().filter(|text| after.contains(text)).count();
    let row = 14;
    assert!(
        stays + row >= before.len(),
        "{stays} of {} stand",
        before.len()
    );
}

/// The arrows walk the rows from top to bottom, however they are sorted.
#[test]
fn the_rows_are_counted_through_after_every_sort() {
    let mut app = app();
    stood(&mut app, "tables");
    let walked = |app: &mut App| {
        let world = app.world_mut();
        let mut rows: Vec<(u16, String)> = world
            .query::<(&Stop, &Action)>()
            .iter(world)
            .filter_map(|(stop, action)| match action {
                Action::Do(Act::Open(Detail::Table(game))) => Some((stop.item, game.clone())),
                _ => None,
            })
            .collect();
        rows.sort_unstable();
        rows.into_iter().map(|(_, game)| game).collect::<Vec<_>>()
    };
    let shown = |app: &App| {
        let sheet = page(app).sheet().expect("said");
        let Some(Block::Table(table)) = sheet
            .blocks
            .iter()
            .find(|block| matches!(block, Block::Table(_)))
        else {
            panic!("a table");
        };
        table
            .rows
            .iter()
            .map(|row| row.key.clone())
            .collect::<Vec<_>>()
    };
    let first = walked(&mut app);
    assert_eq!(first, shown(&app));
    let world = app.world_mut();
    let sort = world
        .query::<&Action>()
        .iter(world)
        .filter(|action| matches!(action, Action::Do(Act::Sort { number: true, .. })))
        .last()
        .cloned()
        .expect("a head one sorts by");
    presses(&mut app, &sort);
    let sorted = walked(&mut app);
    assert_eq!(sorted, shown(&app));
    assert_ne!(sorted, first);
}

/// Every control has its place in the order of the Tab key.
#[test]
fn every_control_is_in_the_order_of_the_tab_key() {
    let mut app = app();
    let known = |app: &mut App, spec: &str| {
        let world = app.world_mut();
        let orders: [&TabOrder; 2] = [&stops::PAGE, &stops::QUESTION];
        let mut seen = std::collections::BTreeSet::new();
        for stop in world.query::<&Stop>().iter(world) {
            let order = orders.iter().find(|order| order.name == stop.table);
            let order = order.unwrap_or_else(|| panic!("{spec}: {stop:?} is of no order"));
            assert!(order.stops.contains(&stop.id), "{spec}: {stop:?}");
            assert!(
                seen.insert((stop.table, stop.id, stop.item)),
                "{spec}: {stop:?} stands twice"
            );
        }
        assert!(seen.len() > 3, "{spec}");
    };
    for section in Section::ALL {
        for part in ["", " part1", " part2", " open", " ask"] {
            let spec = format!("{}{part}", section.key());
            stood(&mut app, &spec);
            known(&mut app, &spec);
        }
    }
}

#[test]
fn a_game_is_not_ended_without_a_reason_and_esc_answers_the_question_only() {
    let mut app = app();
    stood(&mut app, "tables");
    does(&mut app, Act::Open(Detail::Table("game-0".into())));
    let ask = {
        let world = app.world_mut();
        world
            .query::<&Action>()
            .iter(world)
            .find(|action| matches!(action, Action::Do(Act::Ask(Intent::Close { .. }))))
            .cloned()
            .expect("it can be ended")
    };
    presses(&mut app, &ask);
    let title = page(&app).desk.asked().expect("asked").said(Lang::En).title;
    assert!(says(&mut app, &title));
    does(&mut app, Act::Go);
    assert!(
        page(&app).desk.asked().is_some_and(|asked| !asked.sent),
        "not without a reason"
    );
    writes(&mut app, Field::Line(0), &"x".repeat(5_000));
    let most = page(&app).desk.asked().expect("asked").most();
    let long = written(&app, 0).chars().count();
    assert_eq!(long, most, "no more than the gateway takes");
    escape(&mut app);
    assert!(
        page(&app).desk.asked().is_none(),
        "the question is answered"
    );
    assert!(page(&app).is_open(), "and the page stands");
    assert!(!says(&mut app, &title));
    escape(&mut app);
    assert!(!page(&app).is_open());
}

struct Slow {
    heard: mpsc::Sender<String>,
    may: Mutex<mpsc::Receiver<Result<(), Trouble>>>,
}

impl Slow {
    /// Waits until the test says what came of it.
    fn may(&self) -> Result<(), Trouble> {
        let may = self.may.lock().expect("one order at a time");
        may.recv().unwrap_or(Err(Trouble::Unreachable))
    }
}

impl worker::Door for Slow {
    fn renew(&self) -> Result<(), Trouble> {
        Ok(())
    }
    fn read(&self, _: baylee_account::Reading<'_>) -> Result<Vec<u8>, baylee_account::Refusal> {
        Err(baylee_account::Refusal::Unavailable)
    }
    fn question(
        &self,
        _: &baylee_client_core::manage::asks::Question,
    ) -> Result<Vec<u8>, baylee_account::Refusal> {
        Err(baylee_account::Refusal::Unavailable)
    }
    fn gateways(&self) -> Result<Vec<baylee_account::ListedGateway>, baylee_account::Error> {
        Ok(Vec::new())
    }
    fn central(
        &self,
        _: baylee_account::admin::client::Ask,
    ) -> Result<serde_json::Value, baylee_account::Error> {
        Err(baylee_account::Error::Unavailable)
    }
    fn change(
        &self,
        _: baylee_account::admin::client::Change,
    ) -> Result<serde_json::Value, baylee_account::Error> {
        Err(baylee_account::Error::Unavailable)
    }
    fn end(&self, game: &str, reason: &str) -> Result<(), Trouble> {
        let _ = self.heard.send(format!("{game}: {reason}"));
        self.may()
    }
    fn order(&self, order: &Order) -> Result<(), Trouble> {
        let _ = self.heard.send(format!("{order:?}"));
        self.may()
    }
    fn follow(&self, _: &str) -> Result<Following, Trouble> {
        Err(Trouble::Full)
    }
    fn leave(&self) {}
}

/// From the button to the line under the page: an order goes out once, with
/// its reason, however often one asks, cancels and asks again while it is on
/// its way.
#[test]
fn an_order_goes_out_once_however_often_one_asks() {
    let mut app = app();
    stood(&mut app, "tables");
    let (heard, orders) = mpsc::channel();
    let (allow, may) = mpsc::channel();
    app.world_mut().resource_mut::<Page>().worker = Worker::start(Slow {
        heard,
        may: Mutex::new(may),
    });
    let sent = |app: &App| page(app).desk.asked().map(|asked| asked.sent);
    let ask = |app: &mut App| {
        app.world_mut()
            .resource_mut::<Page>()
            .desk
            .press(close(), "", Lang::En, seed::CLOCK, 0.0);
        app.update();
        app.update();
    };
    ask(&mut app);
    writes(&mut app, Field::Line(0), " stuck ");
    does(&mut app, Act::Go);
    assert_eq!(sent(&app), Some(true));
    does(&mut app, Act::Go);
    does(&mut app, Act::Cancel);
    assert_eq!(sent(&app), None);
    ask(&mut app);
    writes(&mut app, Field::Line(0), "again");
    does(&mut app, Act::Go);
    does(&mut app, Act::Cancel);
    allow.send(Ok(())).expect("the gateway listens");
    let until = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while page(&app).desk.said().is_none() && std::time::Instant::now() < until {
        std::thread::sleep(std::time::Duration::from_millis(2));
        app.update();
    }
    assert!(page(&app).desk.said().is_some(), "and it is said");
    // Without the page the thread ends, and with it what it was told.
    drop(allow);
    app.world_mut().resource_mut::<Page>().close();
    let orders: Vec<_> = orders.iter().collect();
    assert_eq!(orders, ["game-0: stuck"]);
}

#[test]
fn a_server_that_says_nothing_leaves_skeletons_and_one_that_refuses_says_so() {
    let mut app = app();
    for section in Section::ALL {
        // A card is only looked for once something is typed.
        let find = if section == Section::Cards {
            " found"
        } else {
            ""
        };
        stood(&mut app, &format!("{}{find} loading", section.key()));
        let reading = Phrase::ManageReading.text(Lang::En);
        assert!(says(&mut app, reading), "{section:?}");
        stood(&mut app, &format!("{}{find} refused", section.key()));
        let why = Trouble::Unreachable.phrase().text(Lang::En);
        assert!(says(&mut app, why), "{section:?}");
        assert!(offers(&mut app, &Act::Retry), "{section:?}");
    }
}

#[test]
fn an_answer_stays_with_its_age_while_the_server_says_nothing_more() {
    let mut app = app();
    stood(&mut app, "statistics old");
    let sheet = page(&app).sheet().expect("said").clone();
    let why = sheet.stale.clone().expect("it says that this is old");
    assert!(why.starts_with(Trouble::Unreachable.phrase().text(Lang::En)));
    assert!(
        matches!(sheet.blocks.first(), Some(Block::Tiles(_))),
        "{:?}",
        sheet.blocks.first()
    );
    assert!(says(&mut app, &why));
}

#[test]
fn what_was_read_under_a_right_that_is_over_is_shown_no_longer() {
    let mut app = app();
    stood(&mut app, "tables");
    assert!(says(&mut app, "Forest night"));
    let mut stands = app.world_mut().resource_mut::<Page>();
    seed::refuse(&mut stands, Trouble::RightEnded);
    stands
        .desk
        .take(&Wanted::Overview, Err(Trouble::RightEnded), 1.0);
    app.update();
    app.update();
    assert!(!says(&mut app, "Forest night"));
    assert!(says(&mut app, Trouble::RightEnded.phrase().text(Lang::En)));
}

#[test]
fn closing_the_page_keeps_its_place_and_nothing_it_read() {
    let mut page = Page::default();
    seed::page(&mut page, 9, "statistics");
    page.close();
    assert!(!page.is_open() && page.holds_keys());
    assert_eq!(page.desk.section(), Section::Statistics);
    assert!(page.worker.is_none() && page.sheet.is_none());
    assert!(page.desk.answers().of(&Wanted::Overview).is_none());
}

#[test]
fn a_followed_game_spends_its_first_ticket_then_asks_for_others() {
    let (asks, asked) = mpsc::sync_channel(1);
    let first = |everything, withheld: Option<&str>| baylee_account::Following {
        ticket: zeroize::Zeroizing::new("first".into()),
        everything,
        withheld: withheld.map(str::to_owned),
    };
    // What the gateway said of the game; a word this client does not know is
    // one of another version.
    for (said, withheld) in [
        ("switched_off", Withheld::SwitchedOff),
        ("before_update", Withheld::OtherVersion),
        ("some_later_reason", Withheld::OtherVersion),
    ] {
        let kept = followed("g", first(false, Some(said)), asks.clone());
        assert_eq!(kept.withheld, Some(withheld), "{said}");
    }
    let followed = followed("g", first(true, None), asks);
    assert_eq!(followed.withheld, None);
    let dial = || (followed.tickets)();
    assert_eq!(dial().take(), Some(TicketAnswer::Ticket("first".into())));
    let second = dial();
    assert_eq!(second.take(), None, "it is on its way");
    let Ok(Ask::Ticket { game, give }) = asked.try_recv() else {
        panic!("a ticket was asked for");
    };
    assert_eq!(game, "g");
    give(TicketAnswer::Ticket("second".into()));
    assert_eq!(second.take(), Some(TicketAnswer::Ticket("second".into())));
    drop(asked);
    assert!(matches!(dial().take(), Some(TicketAnswer::Failed(_))));
}

/// The header's gateway is one control: the administration behind it, or what
/// everybody else sees.
#[test]
fn only_an_administrator_s_gateway_opens_the_page() {
    use crate::lobby::Press;
    use crate::lobby::header::{HeaderMenu, HeaderPress};
    use crate::lobby::tests::{headless, press, stocked};
    let gateway = Press::Header(HeaderPress::Gateway);
    let mut app = headless();
    stocked(&mut app);
    app.update();
    press(&mut app, gateway);
    app.update();
    assert!(!page(&app).is_open());
    let menu = app.world().resource::<LobbyState>().header_menu;
    assert_eq!(menu, Some(HeaderMenu::Gateway));

    let mut app = headless();
    stocked(&mut app);
    app.world_mut().resource_mut::<Right>().answer = Some(true);
    app.update();
    press(&mut app, gateway);
    app.update();
    assert!(page(&app).is_open());
    assert_eq!(app.world().resource::<LobbyState>().header_menu, None);
    // The page and the end of the right: the door goes with it.
    app.world_mut().resource_mut::<Page>().desk.take(
        &Wanted::Overview,
        Err(Trouble::RightEnded),
        0.0,
    );
    app.update();
    assert!(!app.world().resource::<LobbyState>().administers);
}

/// Central's administrators find Central's part at a gateway that is not
/// theirs: its menu has the door, and nothing of the gateway stands behind it.
#[test]
fn a_central_administrator_finds_central_at_every_gateway() {
    use crate::lobby::Press;
    use crate::lobby::header::{HeaderMenu, HeaderPress};
    use crate::lobby::tests::{headless, press, stocked};
    let mut app = headless();
    stocked(&mut app);
    let (send, receive) = mpsc::sync_channel(1);
    send.send(Told {
        gateway: Some(false),
        central: Some(true),
    })
    .expect("room");
    app.world_mut().resource_mut::<Right>().asking = Some(Mutex::new(receive));
    app.update();
    assert!(!app.world().resource::<LobbyState>().administers);
    press(&mut app, Press::Header(HeaderPress::Gateway));
    app.update();
    let menu = app.world().resource::<LobbyState>().header_menu;
    assert_eq!(menu, Some(HeaderMenu::Gateway));
    assert!(!page(&app).is_open());

    press(&mut app, Press::Header(HeaderPress::Administration));
    app.update();
    let page = page(&app);
    assert!(page.is_open());
    let sides: Vec<Side> = page
        .desk
        .sections()
        .into_iter()
        .map(Section::side)
        .collect();
    assert!(!sides.is_empty() && sides.iter().all(|side| *side == Side::Central));
    assert_eq!(page.desk.section().side(), Side::Central);
}

/// What a chart opens at a place is what stands there, and a chart one does
/// not point at opens nothing.
#[test]
fn a_chart_opens_what_one_points_at() {
    let mut app = app();
    stood(&mut app, "statistics");
    assert_eq!(page(&app).opens("games-by-day"), None);
    app.world_mut().resource_mut::<Page>().pointed = plot::Pointed::to("games-by-day", 3);
    let opens = page(&app).opens("games-by-day").expect("a day's games");
    assert_eq!(page(&app).opens("players-by-day"), None);
    presses(&mut app, &Action::Pointed("games-by-day"));
    assert_eq!(page(&app).desk.section(), Section::Games);
    drop(opens);
}

/// An order of the desk's is carried by the worker as the deed it is.
#[test]
fn an_order_without_a_server_says_that_it_was_not_done() {
    let mut page = Page::default();
    let deed = Deed::Close {
        game: "game-0".into(),
        reason: "stuck".into(),
    };
    page.desk.press(close(), "", Lang::En, seed::CLOCK, 0.0);
    let gone = page
        .desk
        .press(Act::Go, "stuck", Lang::En, seed::CLOCK, 0.0);
    assert_eq!(gone, [Effect::Do(deed.clone())]);
    carry_out(&mut page, None, Effect::Do(deed), 0.0);
    let said = page.desk.said().map(|line| line.tone);
    let asked = page.desk.asked().and_then(|asked| asked.trouble);
    assert!(said == Some(Tone::Bad) || asked == Some(Trouble::Unreachable));
}
