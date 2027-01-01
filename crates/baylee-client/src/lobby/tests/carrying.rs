//! A release over the temporary destinations, through the real lobby systems.
#[allow(clippy::wildcard_imports)]
use super::*;
use bevy::picking::{
    backend::HitData,
    pointer::{PointerAction, PointerId, PointerInput},
};
use bevy::time::TimeUpdateStrategy;
use std::time::Duration;

pub(in crate::lobby) fn editor() -> App {
    let mut app = headless();
    in_a_window(&mut app);
    sized(&mut app, 1440.);
    stocked(&mut app);
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .build_deck();
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
        32,
    )));
    app.update();
    app.update();
    app
}

pub(in crate::lobby) fn down(app: &mut App, pointer: PointerId) -> Entity {
    grip(app, pointer, BuildPress::Inspect(0))
}

fn grip(app: &mut App, pointer: PointerId, source: BuildPress) -> Entity {
    // A renderer mounts the virtual row. The headless tree has no layout.
    let row = app.world_mut().spawn(Press::Build(source)).id();
    start(app, row, pointer);
    row
}

pub(in crate::lobby) fn start(app: &mut App, row: Entity, pointer: PointerId) {
    press_on(app, row, pointer);
    app.update();
}

fn press_on(app: &mut App, row: Entity, pointer: PointerId) {
    let mut event = aimed(
        row,
        crate::test_pointer::Press {
            button: PointerButton::Primary,
            hit: HitData::new(Entity::PLACEHOLDER, 0., None, None),
            count: 1,
        },
    );
    event.pointer.id = pointer;
    app.world_mut().write_message(event);
}

#[test]
fn the_background_picked_behind_a_row_cannot_take_its_grip() {
    let mut app = editor();
    let at = middle(&mut app);
    let row = app
        .world_mut()
        .spawn(Press::Build(BuildPress::Inspect(0)))
        .id();
    let background = app.world_mut().spawn_empty().id();
    press_on(&mut app, row, PointerId::Mouse);
    press_on(&mut app, background, PointerId::Mouse);
    app.update();
    step(&mut app, PointerId::Mouse, at, false);
    assert!(app.world().resource::<carry::Hand>().active);
    step(&mut app, PointerId::Mouse, at, true);
    assert_eq!(deck(&app).count_of(0, Zone::Side), 1);
}

pub(in crate::lobby) fn step(app: &mut App, pointer: PointerId, pos: Vec2, up: bool) {
    let mut location = aimed(
        Entity::PLACEHOLDER,
        crate::test_pointer::Over {
            hit: HitData::new(Entity::PLACEHOLDER, 0., None, None),
        },
    )
    .pointer
    .location();
    location.position = pos;
    let action = if up {
        PointerAction::Release(PointerButton::Primary)
    } else {
        PointerAction::Move { delta: pos }
    };
    app.world_mut()
        .write_message(PointerInput::new(pointer, location, action));
    app.update();
}

fn deck(app: &App) -> &baylee_client_core::deckbuilder::DeckBuilder {
    app.world().resource::<LobbyState>().lobby.builder()
}

/// The compact toolbar's measured space in a test without a layout pass.
pub(in crate::lobby) fn middle(app: &mut App) -> Vec2 {
    let scale = app.world().get_resource::<UiScale>().map_or(1., |ui| ui.0);
    let at = Vec2::new(720., 80. * scale);
    app.world_mut().spawn((
        carry::Dock,
        ComputedNode {
            size: Vec2::new(800., 58.) * scale,
            inverse_scale_factor: 1. / scale,
            ..default()
        },
        bevy::ui::UiGlobalTransform::from_translation(at),
    ));
    at
}

#[test]
fn a_row_moves_one_copy_and_the_command_role_follows_the_card() {
    let mut app = editor();
    let mut cards = pool_cards();
    cards[0].commander = true;
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .builder_mut()
        .set_pool(cards, true);
    app.update();
    let scale = app.world().get_resource::<UiScale>().map_or(1., |ui| ui.0);
    let centre = middle(&mut app);
    let drag = |app: &mut App, source, offset| {
        grip(app, PointerId::Mouse, source);
        let to = centre + Vec2::new(offset * scale, 0.);
        step(app, PointerId::Mouse, to, false);
        step(app, PointerId::Mouse, to, true);
    };
    drag(&mut app, BuildPress::Inspect(0), 198.);
    assert!(deck(&app).is_commander(0));
    assert_eq!(deck(&app).count_of(0, Zone::Main), 1);
    drag(&mut app, BuildPress::InspectCommander(0), 0.);
    assert!(!deck(&app).is_commander(0));
    assert_eq!(deck(&app).count_of(0, Zone::Main), 0);
    assert_eq!(deck(&app).count_of(0, Zone::Side), 1);
    press(
        &mut app,
        Press::Build(BuildPress::SetTab(crate::buildui::DeckTab::Side)),
    );
    drag(&mut app, BuildPress::InspectRow(0), -198.);
    assert_eq!(deck(&app).count_of(0, Zone::Main), 1);
    assert_eq!(deck(&app).count_of(0, Zone::Side), 0);
    press(
        &mut app,
        Press::Build(BuildPress::SetTab(crate::buildui::DeckTab::Main)),
    );
    drag(&mut app, BuildPress::InspectRow(0), 198.);
    assert!(deck(&app).entries(Zone::Main).is_empty());
}

#[test]
fn replacing_the_catalog_never_moves_the_new_card_at_the_old_slot() {
    let mut app = editor();
    down(&mut app, PointerId::Mouse);
    let at = middle(&mut app);
    step(&mut app, PointerId::Mouse, at, false);
    let mut cards = pool_cards();
    cards.reverse();
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .builder_mut()
        .set_pool(cards, true);
    step(&mut app, PointerId::Mouse, at, true);
    assert!(deck(&app).entries(Zone::Side).is_empty());
}

#[test]
fn deck_board_accepts_tray_and_zone_drops_then_undoes_the_bin() {
    use crate::buildui::{DeckTab, board::Action};
    use baylee_client_core::deckbuilder::board::Card;
    let mut app = editor();
    press(&mut app, Action::View(true).press());
    press(&mut app, Action::Tray.press());
    let at = Vec2::new(520., 260.);
    let scale = app.world().get_resource::<UiScale>().map_or(1., |ui| ui.0);
    let target = app
        .world_mut()
        .spawn((
            carry::Target::Tab(DeckTab::Main),
            ComputedNode {
                size: Vec2::new(420., 200.),
                inverse_scale_factor: 1. / scale,
                ..default()
            },
            bevy::ui::UiGlobalTransform::from_translation(at),
        ))
        .id();
    let drag = |app: &mut App, source, destination| {
        app.world_mut().entity_mut(target).insert(destination);
        grip(app, PointerId::Mouse, source);
        step(app, PointerId::Mouse, at, false);
        if destination == carry::Target::Tab(DeckTab::Side) {
            assert!(app.world().resource::<LobbyState>().build.board.side);
        }
        step(app, PointerId::Mouse, at, true);
    };
    let card = |zone| {
        BuildPress::Board(Action::Select(Card {
            zone,
            row: 0,
            slot: 0,
            leader: false,
        }))
    };
    drag(
        &mut app,
        BuildPress::AddFromPool(0, false),
        carry::Target::Tab(DeckTab::Main),
    );
    assert_eq!(deck(&app).counts().main, 1);
    drag(
        &mut app,
        card(Zone::Main),
        carry::Target::Tab(DeckTab::Side),
    );
    assert_eq!(deck(&app).counts().side, 1);
    drag(
        &mut app,
        card(Zone::Side),
        carry::Target::Tab(DeckTab::Main),
    );
    assert_eq!(deck(&app).counts().main, 1);
    drag(&mut app, card(Zone::Main), carry::Target::Pool);
    assert_eq!(deck(&app).counts().main, 0);
    press(&mut app, Action::History(false).press());
    assert_eq!(deck(&app).counts().main, 1);
}

#[test]
fn the_sideboard_drop_is_one_press_even_if_the_source_unmounts() {
    let mut app = editor();
    let row = down(&mut app, PointerId::Mouse);
    let at = middle(&mut app);
    step(&mut app, PointerId::Mouse, Vec2::X * 6., false);
    assert!(!app.world().resource::<carry::Hand>().active);
    step(&mut app, PointerId::Mouse, at, false);
    assert!(app.world().resource::<carry::Hand>().active);
    assert_eq!(deck(&app).count_of(0, Zone::Side), 0);
    app.world_mut().despawn(row);
    step(&mut app, PointerId::Mouse, at, true);
    let mut click = editor();
    let button = click
        .world_mut()
        .spawn(Press::Build(BuildPress::AddFromPool(0, true)))
        .id();
    tap(&mut click, button);
    click.update();
    assert_eq!(deck(&app).count_of(0, Zone::Side), 1);
    assert_eq!(
        deck(&app).entries(Zone::Side),
        deck(&click).entries(Zone::Side)
    );
    assert_eq!(deck(&app).changes(), deck(&click).changes());
}

#[test]
fn moving_before_a_hold_only_scrolls_even_after_a_pause() {
    for rest in [false, true] {
        let mut app = editor();
        let pointer = PointerId::Touch(7);
        down(&mut app, pointer);
        if !rest {
            step(&mut app, pointer, Vec2::Y * 30., false);
        }
        for _ in 0..8 {
            app.update();
        }
        let at = middle(&mut app);
        step(&mut app, pointer, at, false);
        assert_eq!(app.world().resource::<carry::Hand>().active, rest);
        step(&mut app, pointer, at, true);
        assert_eq!(deck(&app).count_of(0, Zone::Side), u16::from(rest));
    }
}

#[test]
fn escape_outside_and_a_refused_leader_consume_the_release() {
    for case in 0..3 {
        let mut app = editor();
        let row = down(&mut app, PointerId::Mouse);
        let mut at = middle(&mut app);
        if case == 1 {
            at = Vec2::new(1., 1.);
        }
        if case == 2 {
            at.x += 198. * app.world().get_resource::<UiScale>().map_or(1., |ui| ui.0);
        }
        step(&mut app, PointerId::Mouse, at, false);
        if case == 0 {
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .press(KeyCode::Escape);
            app.update();
            assert!(!app.world().resource::<carry::Hand>().active);
        }
        if case == 2 {
            assert!(
                labels(&mut app)
                    .iter()
                    .any(|label| label == Phrase::BadgeNoLeader.text(Lang::En))
            );
        }
        tap(&mut app, row);
        step(&mut app, PointerId::Mouse, at, true);
        assert_eq!(deck(&app).changes(), 0);
        assert!(deck(&app).entries(Zone::Side).is_empty());
        assert!(matches!(
            app.world().resource::<LobbyState>().lobby.screen(),
            Screen::Build
        ));
    }
}
