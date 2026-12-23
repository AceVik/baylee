//! The older tables on the Table tab: the tab is the current table's alone,
//! the list opens from it, one table's chat is read there, and deleting
//! asks once.

use baylee_client_core::social::{ChatTab, Effect, RosterSeat, TableContext};
use baylee_protocol::social::{Conv, Person};
use bevy::prelude::*;

use super::pane::{ALICE, BOB, Rig};
use crate::social::SocialHost;
use crate::social::window::{self, ChatPress, Older, OlderPress, Part};
use crate::ui_button::testing;

/// Three games in the order they were played.
pub(super) const FIRST: &str = "0199c000-0000-7000-8000-000000000001";
pub(super) const SECOND: &str = "0199d000-0000-7000-8000-000000000002";
const THIRD: &str = "0199e000-0000-7000-8000-000000000003";

/// The window with real presses.
pub(super) fn rig() -> Rig {
    let mut rig = Rig::new(true);
    let world = rig.app.world_mut();
    let window = world
        .query_filtered::<Entity, With<Window>>()
        .single(world)
        .unwrap();
    world.entity_mut(window).insert(bevy::window::PrimaryWindow);
    testing::install(&mut rig.app);
    rig
}

pub(super) fn sit(rig: &mut Rig, game: Option<&str>) {
    let table = game.map(|game| TableContext {
        game: game.into(),
        playing: true,
        roster: vec![
            RosterSeat {
                seat: 0,
                handle: format!("Alice#{ALICE}"),
                team: None,
                guest: false,
            },
            RosterSeat {
                seat: 1,
                handle: format!("Bob#{BOB}"),
                team: None,
                guest: false,
            },
        ],
        me_seat: Some(0),
        my_team: None,
        watching: false,
        format: Some("commander".into()),
    });
    let mut host = rig.app.world_mut().resource_mut::<SocialHost>();
    let effects = host.machine.as_mut().unwrap().on_table(table);
    host.carry_out(effects);
}

/// Bob says `text` at `game`.
pub(super) fn hear(rig: &mut Rig, game: &str, text: &str) {
    let bob = Person {
        tag: BOB.into(),
        handle: format!("Bob#{BOB}"),
        guest: false,
    };
    let mut host = rig.app.world_mut().resource_mut::<SocialHost>();
    let conv = Conv::Table { game: game.into() };
    let effects = host.machine.as_mut().unwrap().file_seeded_line(
        &conv,
        &bob,
        text,
        false,
        1_800_000_000_000,
        text,
    );
    for effect in effects {
        if let Effect::Toast(toast) = effect {
            host.toasts.push_back(toast);
        }
    }
}

fn press(rig: &mut Rig, press: OlderPress) {
    let control = rig
        .app
        .world_mut()
        .query::<(Entity, &ChatPress)>()
        .iter(rig.app.world())
        .find_map(|(e, p)| (*p == ChatPress::Older(press.clone())).then_some(e))
        .unwrap_or_else(|| panic!("no control for {press:?}"));
    testing::click(&mut rig.app, control);
    rig.frames(3);
}

/// Every word drawn under the chat's list.
fn words(rig: &mut Rig) -> Vec<String> {
    let list = rig.part(Part::List);
    rig.below(list)
        .into_iter()
        .filter_map(|e| rig.app.world().get::<Text>(e).map(|t| t.0.clone()))
        .collect()
}

fn composer_shows(rig: &mut Rig) -> bool {
    let composer = rig.part(Part::Composer);
    rig.app.world().get::<Node>(composer).unwrap().display != Display::None
}

fn two_older_tables() -> Rig {
    let mut rig = rig();
    sit(&mut rig, Some(FIRST));
    hear(&mut rig, FIRST, "at the first");
    sit(&mut rig, Some(SECOND));
    hear(&mut rig, SECOND, "at the second");
    sit(&mut rig, Some(THIRD));
    rig.open(ChatTab::Table);
    rig.frames(3);
    rig
}

#[test]
fn the_table_tab_starts_empty_at_a_new_table_and_leads_to_the_older_ones() {
    let mut rig = two_older_tables();
    assert_eq!(rig.rows(), [], "nothing was said at this table");
    assert!(composer_shows(&mut rig));

    press(&mut rig, OlderPress::List);
    let list = words(&mut rig);
    assert_eq!(
        list.iter().filter(|w| *w == "Bob").count(),
        2,
        "one row a table, by who sat there: {list:?}"
    );
    assert!(list.iter().any(|w| w.contains("Commander")), "{list:?}");
    assert!(!composer_shows(&mut rig), "an older table is only read");

    press(&mut rig, OlderPress::Open(FIRST.into()));
    let read: Vec<String> = rig.rows().into_iter().map(|(_, id)| id).collect();
    assert_eq!(read, ["at the first"], "one table's chat, not every one's");

    press(&mut rig, OlderPress::List);
    press(&mut rig, OlderPress::Back);
    assert_eq!(rig.rows(), []);
    assert!(composer_shows(&mut rig));
}

#[test]
fn a_table_is_deleted_on_the_second_press_and_any_other_press_takes_the_first_back() {
    let mut rig = two_older_tables();
    let older = |rig: &Rig| rig.machine().older_tables().len();
    press(&mut rig, OlderPress::List);
    let first = OlderPress::Delete(Some(FIRST.into()));
    press(&mut rig, first.clone());
    assert_eq!(older(&rig), 2, "asked first");
    // Another row's button: a question of its own.
    press(&mut rig, OlderPress::Delete(Some(SECOND.into())));
    assert_eq!(older(&rig), 2);
    press(&mut rig, first.clone());
    press(&mut rig, first);
    assert_eq!(older(&rig), 1);
    assert_eq!(rig.machine().older_tables()[0].game, SECOND);

    press(&mut rig, OlderPress::Delete(None));
    press(&mut rig, OlderPress::Delete(None));
    assert_eq!(older(&rig), 0);
}

#[test]
fn in_the_lobby_the_table_tab_is_drawn_for_the_older_tables_alone() {
    let mut rig = Rig::new(true);
    assert!(!window::drawn_tabs(rig.machine(), false).contains(&ChatTab::Table));
    sit(&mut rig, Some(FIRST));
    hear(&mut rig, FIRST, "at the first");
    sit(&mut rig, None);
    assert!(window::drawn_tabs(rig.machine(), false).contains(&ChatTab::Table));
    rig.open(ChatTab::Table);
    rig.frames(3);
    let ui = rig.app.world().resource::<crate::social::ChatUi>();
    assert_eq!(
        window::older_view(rig.machine(), ui),
        Some(Older::List),
        "with no table to go back to, the tab is the list"
    );
    assert!(words(&mut rig).iter().any(|w| w == "Bob"));
}

#[test]
fn what_was_unread_at_a_table_left_behind_is_no_news() {
    let mut rig = Rig::new(true);
    sit(&mut rig, Some(FIRST));
    hear(&mut rig, FIRST, "good game");
    let all = baylee_client_core::social::TabFilter::standard(ChatTab::All);
    assert_eq!(rig.machine().unread_where(&all).0, 1);
    sit(&mut rig, None);
    rig.frames(3);
    assert_eq!(rig.machine().unread_where(&all).0, 0);
}
