//! The administrator's page, headless: what opens and closes it, what it asks
//! before a game ends, and that new answers draw no row again.

use super::*;
use crate::hud::UiFonts;
use crate::shellkit::focus::Stop;
use baylee_client_core::i18n::Lang;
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
        let mut rows: Vec<(u8, String)> = world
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
        .zip(0_u8..)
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
        .query::<&Node>()
        .iter(world)
        .filter(|node| node.display == Display::None)
        .count();
    let free = ["game-0", "game-1", "game-6", "game-7"];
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
            ranked: true,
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
    let followed = followed("g", Zeroizing::new("first".into()), asks);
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
    app.world_mut().resource_mut::<Page>().trouble = Some(Trouble::RightEnded);
    app.update();
    assert!(!app.world().resource::<LobbyState>().administers);
}
