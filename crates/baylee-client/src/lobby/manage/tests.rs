//! The administrator's page, headless: what opens and closes it, what it asks
//! before a game ends, and that new answers draw no row again.

use super::*;
use crate::hud::UiFonts;
use crate::shellkit::focus::Stop;
use crate::ui_button::testing;
use baylee_client_core::i18n::Lang;
use baylee_client_core::manage::say;
use bevy::input_focus::InputFocus;

fn app() -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_message::<Activated>()
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<InputFocus>()
        .init_resource::<UiFonts>()
        .init_resource::<LobbyState>();
    crate::ui_button::install(&mut app);
    app.init_resource::<Page>()
        .add_systems(Update, (act, typed, draw::draw, question::draw).chain());
    app
}

fn stood(app: &mut App, players: usize, tab: &str) {
    seed::page(&mut app.world_mut().resource_mut::<Page>(), players, tab);
    app.update();
    app.update();
}

fn says(app: &mut App, words: &str) -> bool {
    let world = app.world_mut();
    world
        .query::<&Text>()
        .iter(world)
        .any(|text| text.0.contains(words))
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

fn escape(app: &mut App) {
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::Escape);
    app.update();
    let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
    keys.release(KeyCode::Escape);
    keys.clear();
}

#[test]
fn the_page_says_which_gateway_and_as_what_one_looks() {
    let mut app = app();
    stood(&mut app, 12, "overview");
    assert!(says(&mut app, "Baylee Test Gateway"));
    assert!(says(&mut app, Phrase::ManageRoleCentral.text(Lang::En)));
    assert!(says(&mut app, Phrase::ManageTabGateways.text(Lang::En)));
    // Somebody the gateway's owner appointed sees no other gateway.
    stood(&mut app, 12, "overview gateway");
    assert!(says(&mut app, Phrase::ManageRoleGateway.text(Lang::En)));
    assert!(!says(&mut app, Phrase::ManageTabGateways.text(Lang::En)));
}

#[test]
fn a_new_answer_changes_what_a_row_says_and_draws_none_again() {
    let mut app = app();
    stood(&mut app, 30, "games");
    let before = texts(&mut app);
    {
        let mut page = app.world_mut().resource_mut::<Page>();
        let mut sample = page.sample.clone().expect("measured");
        sample.games[0].rss = 777_000_000;
        page.sample = Some(sample);
        page.revision += 1;
    }
    app.update();
    let after = texts(&mut app);
    let entities = |all: &[(Entity, String)]| all.iter().map(|(e, _)| *e).collect::<Vec<_>>();
    assert_eq!(
        entities(&before),
        entities(&after),
        "every text still stands"
    );
    let changed: Vec<_> = before
        .iter()
        .zip(&after)
        .filter(|(was, is)| was.1 != is.1)
        .map(|(_, is)| is.1.as_str())
        .collect();
    assert_eq!(changed, ["777 MB"], "and only the measurement moved");
}

/// The arrows walk the rows from top to bottom, however they are sorted.
#[test]
fn the_rows_are_counted_through_after_every_sort() {
    let mut app = app();
    stood(&mut app, 30, "games");
    let walked = |app: &mut App| {
        let world = app.world_mut();
        let mut rows: Vec<(u16, String)> = world
            .query::<(&Stop, &Action)>()
            .iter(world)
            .filter_map(|(stop, action)| match action {
                Action::Follow(game) => Some((stop.item, game.clone())),
                _ => None,
            })
            .collect();
        rows.sort_unstable();
        rows
    };
    let shown = |app: &App| {
        let page = app.world().resource::<Page>();
        baylee_client_core::manage::game_rows(
            page.live.as_ref().expect("read"),
            page.sample.as_ref(),
            "",
            page.game_sort,
        )
        .into_iter()
        .zip(0_u16..)
        // What waits is counted, and has nothing to follow.
        .filter(|(row, _)| row.stage == Stage::Playing)
        .map(|(row, n)| (n, row.id))
        .collect::<Vec<_>>()
    };
    let newest = walked(&mut app);
    assert_eq!(newest, shown(&app));
    app.world_mut().resource_mut::<Page>().game_sort = GameSort::Memory;
    app.update();
    let largest = walked(&mut app);
    assert_eq!(largest, shown(&app));
    assert_ne!(newest, largest);
}

/// Where nobody follows a game unseen, no row offers it or excuses itself: the
/// foot says it once.
#[test]
fn a_gateway_that_lets_nobody_watch_unseen_says_so_once() {
    let mut app = app();
    stood(&mut app, 30, "games unwatched");
    let off = Phrase::ManageBarSwitchedOff.text(Lang::En);
    let said = texts(&mut app).iter().filter(|(_, is)| is == off).count();
    assert_eq!(said, 1);
    assert!(!says(&mut app, Phrase::ManageFollow.text(Lang::En)));
    assert!(says(&mut app, Phrase::ManageEnd.text(Lang::En)));
    assert!(!says(&mut app, Phrase::ManageUnseenNote.text(Lang::En)));
    // The one table the reader sits at still says why it is not ended.
    assert!(says(&mut app, Phrase::ManageBarSeated.text(Lang::En)));
}

#[test]
fn a_game_from_before_the_update_says_so_and_its_button_is_off() {
    let mut app = app();
    stood(&mut app, 30, "games");
    assert!(says(&mut app, Phrase::ManageBarBeforeUpdate.text(Lang::En)));
    let world = app.world_mut();
    let off = world
        .query_filtered::<&Action, With<crate::shellkit::controls::Disabled>>()
        .iter(world)
        .cloned()
        .collect::<Vec<_>>();
    assert!(off.contains(&Action::Follow("game-2".into())));
    assert!(!off.contains(&Action::Follow("game-0".into())));
    assert!(
        off.contains(&Action::End("game-4".into())),
        "one sits there"
    );
    // A line for a reason stands only where there is one.
    let nothing_said = world
        .query_filtered::<&Node, With<Text>>()
        .iter(world)
        .filter(|node| node.display == Display::None)
        .count();
    let free = [
        "game-0", "game-1", "game-6", "game-7", "room", "rematch", "draft",
    ];
    assert_eq!(nothing_said, free.len());
}

#[test]
fn a_game_is_not_ended_without_a_reason_and_esc_answers_the_question_only() {
    let mut app = app();
    stood(&mut app, 30, "games");
    let ranked = {
        let mut page = app.world_mut().resource_mut::<Page>();
        page.ending = Some(Ending {
            game: "game-1".into(),
            name: "Quick one".into(),
            kind: Kind::Ranked,
            stage: Stage::Playing,
            sent: false,
            trouble: None,
        });
        page.ending.clone()
    };
    app.update();
    app.update();
    assert!(says(&mut app, Phrase::ManageEndRanked.text(Lang::En)));
    let confirms = |app: &mut App| {
        let world = app.world_mut();
        world
            .query_filtered::<&Action, With<crate::shellkit::controls::Disabled>>()
            .iter(world)
            .any(|action| *action == Action::Confirm)
    };
    assert!(confirms(&mut app), "without a reason it is off");
    let world = app.world_mut();
    let page = world
        .query_filtered::<&Visibility, With<draw::Root>>()
        .single(world);
    assert_eq!(
        page.ok(),
        Some(&Visibility::Hidden),
        "the question stands alone"
    );
    end(&mut app.world_mut().resource_mut::<Page>(), String::new());
    assert_eq!(
        app.world().resource::<Page>().ending,
        ranked,
        "and sends nothing"
    );
    let world = app.world_mut();
    let field = world
        .query::<(Entity, &Field)>()
        .iter(world)
        .find(|(_, field)| **field == Field::Reason)
        .map(|(entity, _)| entity)
        .expect("a reason to write");
    app.world_mut()
        .get_mut::<ShellField>(field)
        .expect("a field")
        .value = "ä".repeat(300);
    app.update();
    app.update();
    let kept = &app.world().get::<ShellField>(field).expect("kept").value;
    assert_eq!(kept.chars().count(), MAX_REASON);
    assert!(!confirms(&mut app), "with one it is on");
    escape(&mut app);
    let page = app.world().resource::<Page>();
    assert!(page.is_open() && page.ending.is_none());
    escape(&mut app);
    let page = app.world().resource::<Page>();
    assert!(!page.is_open() && page.holds_keys(), "the Esc is still its");
}

#[test]
fn what_was_read_under_a_right_that_is_over_is_shown_no_longer() {
    let mut app = app();
    stood(&mut app, 30, "players");
    assert!(says(&mut app, "Ada#1000"));
    take(
        &mut app.world_mut().resource_mut::<Page>(),
        None,
        0.0,
        Said::Failed(What::Live, Trouble::RightEnded),
    );
    app.update();
    app.update();
    assert!(!says(&mut app, "Ada#1000"));
    assert!(says(&mut app, Phrase::ManageRightEnded.text(Lang::En)));
    assert!(
        says(&mut app, "Baylee Test Gateway"),
        "and of which gateway"
    );
}

/// What stands after an answer failed is as old as the last good one, and says
/// so until its own next one: another answer does not make it new.
#[test]
fn what_is_old_says_since_when_until_its_own_answer_comes() {
    let mut app = app();
    stood(&mut app, 30, "games");
    let old = Phrase::ManageAsOf.fill(Lang::En, &[&say::duration(Lang::En, 95 * 60)]);
    let hears = |app: &mut App, said: Said| {
        take(&mut app.world_mut().resource_mut::<Page>(), None, 0.0, said);
        app.update();
        app.update();
    };
    let (overview, live) = {
        let mut page = app.world_mut().resource_mut::<Page>();
        page.due[LIVE].good = Some(-95.0 * 60.0);
        (page.overview.clone(), page.live.clone())
    };
    assert!(!says(&mut app, &old));
    hears(&mut app, Said::Failed(What::Live, Trouble::Unreachable));
    assert!(says(&mut app, &old));
    assert!(says(&mut app, "Forest night"), "and what was read stands");
    hears(&mut app, Said::Overview(Box::new(overview.expect("read"))));
    assert!(says(&mut app, &old), "the counts are not the games");
    // A tab that shows nothing of it says nothing of it.
    app.world_mut().resource_mut::<Page>().tab = Tab::Gateways;
    app.update();
    assert!(!says(&mut app, &old));
    app.world_mut().resource_mut::<Page>().tab = Tab::Games;
    hears(&mut app, Said::Live(Box::new(live.expect("read"))));
    assert!(!says(&mut app, &old));
}

#[test]
fn the_gateways_are_read_again_and_one_stays_where_one_was() {
    let mut app = app();
    stood(&mut app, 12, "gateways");
    let place = |app: &mut App| {
        let world = app.world_mut();
        world
            .query::<(Entity, &draw::Slot)>()
            .iter(world)
            .find(|(_, slot)| **slot == draw::Slot::Body)
            .map(|(entity, _)| entity)
            .expect("the list")
    };
    let body = place(&mut app);
    app.world_mut()
        .entity_mut(body)
        .insert(ScrollPosition(Vec2::new(0.0, 40.0)));
    {
        let mut page = app.world_mut().resource_mut::<Page>();
        let mut gateways = page.gateways.clone().expect("read");
        gateways[1].name = "Southern Cross".into();
        take(&mut page, None, 0.0, Said::Gateways(gateways));
    }
    app.update();
    app.update();
    assert!(says(&mut app, "Southern Cross"));
    assert!(!says(&mut app, "Northern Lights"));
    let scroll = app.world().get::<ScrollPosition>(body).expect("it stands");
    assert!((scroll.y - 40.0).abs() < 0.1, "{scroll:?}");
}

#[test]
fn what_the_gateway_did_not_list_is_counted_under_the_rows() {
    let mut app = app();
    stood(&mut app, 30, "games");
    let of = |shown: &str| Phrase::ManageOfTotal.fill(Lang::En, &[shown, "714"]);
    assert!(!says(&mut app, &of("14")));
    {
        let mut page = app.world_mut().resource_mut::<Page>();
        page.live.as_mut().expect("read").more_tables = 700;
        page.revision += 1;
    }
    app.update();
    app.update();
    assert!(says(&mut app, &of("14")));
    // Nobody can say that there is no such game.
    app.world_mut().resource_mut::<Page>().find = "nowhere".into();
    app.update();
    app.update();
    assert!(says(&mut app, &of("0")));
}

/// A gateway that says when it may answer, and what.
struct Slow {
    heard: mpsc::Sender<(String, String)>,
    may: mpsc::Receiver<Result<(), Trouble>>,
}

impl worker::Door for Slow {
    fn renew(&mut self) -> Result<(), Trouble> {
        Ok(())
    }
    fn read(&self, _: baylee_account::Reading<'_>) -> Result<Vec<u8>, baylee_account::Error> {
        Err(baylee_account::Error::Unavailable)
    }
    fn gateways(&self) -> Result<Vec<ListedGateway>, baylee_account::Error> {
        Ok(Vec::new())
    }
    fn end(&self, game: &str, reason: &str) -> Result<(), Trouble> {
        let _ = self.heard.send((game.to_owned(), reason.to_owned()));
        self.may.recv().unwrap_or(Err(Trouble::Unreachable))
    }
    fn follow(&self, _: &str) -> Result<baylee_account::Following, Trouble> {
        Err(Trouble::Full)
    }
    fn leave(&mut self) {}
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

fn writes(app: &mut App, reason: &str) {
    let world = app.world_mut();
    for (mut field, which) in world.query::<(&mut ShellField, &Field)>().iter_mut(world) {
        if *which == Field::Reason {
            field.value = reason.to_owned();
        }
    }
    app.update();
    app.update();
}

/// From the row's button to the line under the page: an order goes out once,
/// with its reason, however often one asks, cancels and asks again while it is
/// on its way.
#[test]
fn an_order_goes_out_once_however_often_one_asks() {
    let mut app = app();
    testing::install(&mut app);
    app.add_systems(Update, hear.after(act).before(draw::draw));
    stood(&mut app, 30, "games");
    let (heard, orders) = mpsc::channel();
    let (allow, may) = mpsc::channel();
    app.world_mut().resource_mut::<Page>().worker = Worker::start(Slow { heard, may });
    let end = Action::End("game-0".into());
    let sent = |app: &App| {
        let page = app.world().resource::<Page>();
        page.ending.as_ref().map(|ending| ending.sent)
    };
    presses(&mut app, &end);
    presses(&mut app, &Action::Confirm);
    assert_eq!(sent(&app), Some(false), "not without a reason");
    writes(&mut app, " stuck ");
    presses(&mut app, &Action::Confirm);
    assert_eq!(sent(&app), Some(true));
    presses(&mut app, &Action::Confirm);
    presses(&mut app, &Action::Cancel);
    assert_eq!(sent(&app), None);
    presses(&mut app, &end);
    assert_eq!(sent(&app), Some(true), "it is on its way still");
    writes(&mut app, "again");
    presses(&mut app, &Action::Confirm);
    presses(&mut app, &Action::Cancel);
    allow.send(Ok(())).expect("the gateway listens");
    let ended = Phrase::ManageEnded.fill(Lang::En, &["Forest night"]);
    let until = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while !says(&mut app, &ended) && std::time::Instant::now() < until {
        std::thread::sleep(std::time::Duration::from_millis(2));
        app.update();
    }
    assert!(says(&mut app, &ended), "and it is said which game that was");
    // Without the page the thread ends, and with it what it was told.
    drop(allow);
    app.world_mut().resource_mut::<Page>().close();
    let orders: Vec<_> = orders.iter().collect();
    assert_eq!(orders, [("game-0".to_owned(), "stuck".to_owned())]);
}

/// The answer to an order whose question was put away is said all the same,
/// and leaves a question about another game alone.
#[test]
fn an_answer_about_one_game_leaves_the_question_about_another() {
    for trouble in [Trouble::NotNow, Trouble::Unreachable] {
        let mut page = Page::default();
        seed::page(&mut page, 30, "games");
        page.ordered = vec![("game-0".into(), ("Forest night".into(), Stage::Playing))];
        let other = Ending {
            game: "game-1".into(),
            name: "Quick one".into(),
            kind: Kind::Ranked,
            stage: Stage::Playing,
            sent: false,
            trouble: None,
        };
        page.ending = Some(other.clone());
        take(
            &mut page,
            None,
            0.0,
            Said::Ended("game-0".into(), Err(trouble)),
        );
        assert_eq!(page.ending, Some(other));
        assert_eq!(page.said, Some(line_of(trouble)));
        assert!(page.ordered.is_empty());
    }
}

/// "Gateways" is Central's administrators' alone: whoever loses that role
/// with the tab in front is shown the first one.
#[test]
fn a_tab_the_role_does_not_have_is_left() {
    let mut app = app();
    stood(&mut app, 12, "gateways");
    assert!(says(&mut app, "Northern Lights"));
    stood(&mut app, 12, "gateways gateway");
    assert_eq!(app.world().resource::<Page>().tab, Tab::Overview);
    assert!(!says(&mut app, "Northern Lights"));
}

#[test]
fn closing_the_page_keeps_its_tab_and_nothing_it_read() {
    let mut page = Page::default();
    seed::page(&mut page, 9, "games");
    page.close();
    assert!(!page.is_open() && page.holds_keys());
    assert_eq!(page.tab, Tab::Games);
    assert!(page.live.is_none() && page.overview.is_none() && page.worker.is_none());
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

/// The header's gateway is one control: an administrator's page behind it, or
/// what everybody else sees.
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
    assert!(!app.world().resource::<Page>().is_open());
    let menu = app.world().resource::<LobbyState>().header_menu;
    assert_eq!(menu, Some(HeaderMenu::Gateway));

    let mut app = headless();
    stocked(&mut app);
    app.world_mut().resource_mut::<Right>().answer = Some(true);
    app.update();
    press(&mut app, gateway);
    app.update();
    assert!(app.world().resource::<Page>().is_open());
    assert_eq!(app.world().resource::<LobbyState>().header_menu, None);
    // The page and the end of the right: the door goes with it.
    app.world_mut().resource_mut::<Page>().due[LIVE].trouble = Some(Trouble::RightEnded);
    app.update();
    assert!(!app.world().resource::<LobbyState>().administers);
}

/// The tables that wait stand over the running games, with who is there and how
/// one gets in, and are closed with a reason as a game is ended. One the gateway
/// does not close says why.
#[test]
fn a_waiting_table_is_shown_and_closed_with_a_reason() {
    let mut app = app();
    testing::install(&mut app);
    app.add_systems(Update, hear.after(act).before(draw::draw));
    stood(&mut app, 30, "games");
    let words = |phrase: Phrase| phrase.text(Lang::En).to_owned();
    assert!(says(&mut app, &words(Phrase::RoomWaiting)));
    assert!(says(&mut app, &words(Phrase::ManageDrafting)));
    assert!(says(&mut app, &words(Phrase::ManageBarWaits)), "the lab's");
    let about = texts(&mut app);
    let room = about.iter().find(|(_, is)| is.contains("LLM-Merlin"));
    let room = &room.expect("the room's line").1;
    for part in [
        Phrase::ManageFreeChairs.fill(Lang::En, &["1"]),
        words(Phrase::PlayPassword),
        words(Phrase::FormatCommander),
    ] {
        assert!(room.contains(&part), "{part}: {room}");
    }
    let world = app.world_mut();
    let watched: Vec<_> = world.query::<&Action>().iter(world).cloned().collect();
    assert!(!watched.contains(&Action::Follow("room".into())));

    let (heard, orders) = mpsc::channel();
    let (allow, may) = mpsc::channel();
    app.world_mut().resource_mut::<Page>().worker = Worker::start(Slow { heard, may });
    presses(&mut app, &Action::End("draft".into()));
    assert!(says(&mut app, &words(Phrase::ManageCloseDraft)));
    presses(&mut app, &Action::Cancel);
    presses(&mut app, &Action::End("room".into()));
    let title = Phrase::ManageCloseTitle.fill(Lang::En, &["Kitchen table"]);
    assert!(says(&mut app, &title));
    assert!(says(&mut app, &words(Phrase::ManageCloseBody)));
    presses(&mut app, &Action::Confirm);
    writes(&mut app, "too late");
    presses(&mut app, &Action::Confirm);
    allow.send(Ok(())).expect("the gateway listens");
    let closed = Phrase::ManageClosed.fill(Lang::En, &["Kitchen table"]);
    let until = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while !says(&mut app, &closed) && std::time::Instant::now() < until {
        std::thread::sleep(std::time::Duration::from_millis(2));
        app.update();
    }
    assert!(says(&mut app, &closed));
    drop(allow);
    app.world_mut().resource_mut::<Page>().close();
    let orders: Vec<_> = orders.iter().collect();
    assert_eq!(orders, [("room".to_owned(), "too late".to_owned())]);
}

/// A table whose game begins says something else from then on: its row is drawn
/// anew, with what it uses and the way to follow it.
#[test]
fn a_table_that_begins_to_be_played_gets_the_row_of_a_game() {
    let mut app = app();
    stood(&mut app, 30, "games");
    let follows = |app: &mut App| {
        let world = app.world_mut();
        let mut all = world.query::<&Action>();
        all.iter(world).any(|a| *a == Action::Follow("room".into()))
    };
    assert!(!follows(&mut app));
    {
        let mut page = app.world_mut().resource_mut::<Page>();
        let live = page.live.as_mut().expect("read");
        let room = live.tables.iter_mut().find(|table| table.id == "room");
        room.expect("a room").state = Stage::Playing;
        page.revision += 1;
    }
    app.update();
    assert!(follows(&mut app));
}
