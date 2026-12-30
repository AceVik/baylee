use super::*;
use crate::ui_button::testing;
use bevy::picking::pointer::{PointerAction, PointerButton, PointerId};
use bevy::ui::Pressed;

#[test]
fn the_drawn_hud_burger_toggles_through_the_production_pointer_handler_once() {
    let mut app = crate::input::tests::pointer_app(Duel::default());
    testing::install(&mut app);
    let button = burger(
        &mut app.world_mut().commands(),
        &UiFonts::default(),
        Lang::En,
        super::super::Controls::default(),
        false,
    );
    app.world_mut().flush();
    assert!(
        app.world()
            .get::<bevy::ui_widgets::Button>(button)
            .is_some()
    );
    let label = app.world().get::<Children>(button).unwrap()[0];
    assert_eq!(app.world().get::<Pickable>(label), Some(&Pickable::IGNORE));
    testing::frame(
        &mut app,
        PointerId::Mouse,
        Some(button),
        &[PointerAction::Press(PointerButton::Primary)],
    );
    assert!(!app.world().resource::<Duel>().game_menu);
    assert!(app.world().get::<Pressed>(button).is_some());
    testing::frame(
        &mut app,
        PointerId::Mouse,
        Some(button),
        &[PointerAction::Release(PointerButton::Primary)],
    );
    assert!(
        app.world().resource::<Duel>().game_menu,
        "one click opened the game menu"
    );
    assert!(app.world().get::<Pressed>(button).is_none());
    assert_eq!(app.world().resource::<testing::Activations>().0, [button]);
    app.update();
    assert!(app.world().resource::<Duel>().game_menu);
    testing::frame(
        &mut app,
        PointerId::Touch(1),
        Some(button),
        &[PointerAction::Press(PointerButton::Primary)],
    );
    assert!(app.world().resource::<Duel>().game_menu);
    testing::frame(
        &mut app,
        PointerId::Touch(1),
        None,
        &[PointerAction::Release(PointerButton::Primary)],
    );
    assert!(
        !app.world().resource::<Duel>().game_menu,
        "one touch closed it"
    );
    assert_eq!(
        app.world().resource::<testing::Activations>().0,
        [button, button]
    );
    assert!(app.world().resource::<Duel>().outbox().is_empty());
}

/// The game menu's follow switch (report 30.10.2026): it says the table's
/// follow setting, and a click flips `TableSettings::follow` and says so.
#[test]
fn the_follow_switch_says_its_state_and_a_click_flips_it() {
    use super::switches::{FollowSwitch, priority_switches, show_priority_switch};
    let mut app = crate::input::tests::pointer_app(Duel::default());
    testing::install(&mut app);
    app.insert_resource(crate::settings::ClientSettings::default())
        .add_systems(Update, show_priority_switch);
    let _rows = priority_switches(&mut app.world_mut().commands(), &UiFonts::default());
    app.world_mut().flush();
    app.update();
    let label = app
        .world_mut()
        .query_filtered::<Entity, With<FollowSwitch>>()
        .single(app.world())
        .expect("one follow switch");
    let words = |app: &App| app.world().get::<Text>(label).expect("its words").0.clone();
    assert_eq!(words(&app), "Table follows the turn: on");
    let button = app
        .world()
        .get::<ChildOf>(label)
        .expect("in its button")
        .parent();
    testing::frame(
        &mut app,
        PointerId::Mouse,
        Some(button),
        &[PointerAction::Press(PointerButton::Primary)],
    );
    testing::frame(
        &mut app,
        PointerId::Mouse,
        Some(button),
        &[PointerAction::Release(PointerButton::Primary)],
    );
    assert!(
        !app.world()
            .resource::<crate::settings::ClientSettings>()
            .table
            .follow,
        "a click turned the follow off"
    );
    app.update();
    assert_eq!(words(&app), "Table follows the turn: off");
}

/// Seen in a whole draft on 23.12.2026: the house cast a spell while the
/// player's press on "Concede? Press again" was down, the menu was drawn
/// anew, and the press went nowhere.
#[test]
fn a_press_on_a_menu_row_outlives_a_change_of_the_table() {
    let duel = Duel {
        game_menu: true,
        ..Duel::default()
    };
    let mut app = crate::input::tests::pointer_app(duel);
    testing::install(&mut app);
    app.init_resource::<MenuRevision>()
        .init_resource::<UiFonts>()
        .add_systems(Update, sync_menu.after(crate::input::pointer));
    spawn_menu_panel(&mut app.world_mut().commands());
    app.world_mut().flush();
    app.update();
    // The panel shows as it unfolds, which another system does.
    let panel = app
        .world_mut()
        .query_filtered::<Entity, With<MenuPanel>>()
        .single(app.world())
        .expect("one panel");
    app.world_mut()
        .entity_mut(panel)
        .insert(Visibility::Inherited);
    let concede = |app: &mut App| {
        let mut rows = app.world_mut().query::<(Entity, &MenuButton)>();
        let mut found = rows.iter(app.world());
        found
            .find(|(_, row)| row.action == MenuAction::Concede)
            .map(|(row, _)| row)
            .expect("a way to concede")
    };
    let row = concede(&mut app);
    testing::frame(
        &mut app,
        PointerId::Mouse,
        Some(row),
        &[PointerAction::Press(PointerButton::Primary)],
    );
    // What the menu drew last is no longer what the table says.
    app.world_mut()
        .resource_mut::<MenuRevision>()
        .can_offer_draw = true;
    app.update();
    assert_eq!(concede(&mut app), row, "the row under the pointer stands");
    testing::frame(
        &mut app,
        PointerId::Mouse,
        Some(row),
        &[PointerAction::Release(PointerButton::Primary)],
    );
    assert!(
        app.world().resource::<Duel>().concede_armed,
        "the press was a click"
    );
    app.update();
    assert_ne!(
        concede(&mut app),
        row,
        "and the menu is drawn anew after it"
    );
}

#[test]
fn the_menu_opens_at_its_head() {
    let mut app = crate::input::tests::pointer_app(Duel::default());
    testing::install(&mut app);
    app.init_resource::<MenuRevision>()
        .init_resource::<UiFonts>()
        .add_systems(Update, sync_menu.after(crate::input::pointer));
    let panel = spawn_menu_panel(&mut app.world_mut().commands());
    app.world_mut().flush();
    let open = |app: &mut App, open: bool| {
        app.world_mut().resource_mut::<Duel>().game_menu = open;
        app.update();
    };
    open(&mut app, true);
    let left_at = ScrollPosition(Vec2::new(0.0, 80.0));
    app.world_mut().entity_mut(panel).insert(left_at);
    // A row that says something else does not move the page being read.
    app.world_mut().resource_mut::<Duel>().concede_armed = true;
    app.update();
    let stands = |app: &App| app.world().get::<ScrollPosition>(panel).map(|at| at.0.y);
    assert_eq!(stands(&app), Some(80.0));
    open(&mut app, false);
    open(&mut app, true);
    assert_eq!(stands(&app), Some(0.0));
}
