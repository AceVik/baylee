//! The trays of an order, laid out, and cards carried between them.

use super::super::drag::CardDrag;
use super::super::few::{self, Few, Shows};
use super::super::settle::CardSpots;
use super::*;
use crate::hud::HudRoot;
use crate::test_pointer::{Press, aim};
use baylee_client_core::Interaction;
use baylee_client_core::arrange::Row;
use baylee_core::ids::PlayerId;
use baylee_engine::choice::{ArrangePile, ArrangePlace, ArrangePrompt, Pending};
use bevy::picking::backend::HitData;
use bevy::picking::events::{Pointer, PointerMove, PointerPress};
use bevy::picking::pointer::{Location, PointerButton, PointerId};
use bevy::ui::UiGlobalTransform;

const TOP: Row = Row::Pile(0);
const BOTTOM: Row = Row::Pile(1);

/// A scry of `count` cards in the dialog as it opens, laid out.
fn scry(count: u32) -> (App, Few) {
    scry_in(count, standing().place.width)
}

/// The same in a dialog `width` wide.
fn scry_in(count: u32, width: f32) -> (App, Few) {
    let cards: Vec<_> = (1..=count).map(|n| printed(n, 0, "Forest", 1)).collect();
    let ids: Vec<ObjectId> = cards.iter().map(|card| card.id).collect();
    let view = ViewBuilder::new(2).with_looking_at(cards).build();
    let me = PlayerId::new(0);
    let asked = Interaction::new(
        Pending::Arrange {
            player: me,
            cards: ids,
            piles: vec![
                ArrangePile::up_to(ArrangePlace::LibraryTop, count),
                ArrangePile::up_to(ArrangePlace::LibraryBottom, count),
            ],
            prompt: ArrangePrompt::Scry,
        },
        me,
    );
    let mut duel = crate::Duel {
        statics: Some(statics()),
        view: Some(view.clone()),
        ..Default::default()
    };
    duel.browser.follow(&view, Some(&asked));
    let mut look = standing();
    look.mode = ViewMode::Grid;
    look.place.width = width;
    let shows = Shows {
        browser: &duel.browser,
        view: &view,
        interaction: Some(&asked),
        mode: look.mode,
    };
    let few = few::few(shows, (look.place, None), 0.0).expect("a few cards");
    look.few = Some(few);
    look.place.height = few.high;
    duel.interaction = Some(asked);
    let (mut app, _) = crate::face::tests::layout_app();
    app.world_mut().spawn(Window {
        resolution: bevy::window::WindowResolution::new(1280, 720).with_scale_factor_override(1.0),
        ..default()
    });
    app.world_mut().spawn(Camera2d);
    app.insert_resource(duel)
        .init_resource::<CardDrag>()
        .init_resource::<CardSpots>();
    let root = app.world_mut().spawn((HudRoot, Node::default())).id();
    let dialog = spawn_as(&mut app, &view, look, &SaidKeys::default(), None);
    app.world_mut().entity_mut(root).add_child(dialog);
    for _ in 0..3 {
        app.update();
    }
    (app, few)
}

/// Where a card stands.
fn place_of(app: &mut App, card: ObjectId) -> Rect {
    let world = app.world_mut();
    let mut cards = world.query::<(&TrayCard, &ComputedNode, &UiGlobalTransform)>();
    let (_, node, at) = cards
        .iter(world)
        .find(|(it, ..)| it.object == card)
        .expect("the card is shown");
    Rect::from_center_size(at.translation, node.size())
}

fn lies(app: &App, row: Row) -> Vec<u32> {
    let duel = app.world().resource::<crate::Duel>();
    let order = duel.interaction.as_ref().and_then(Interaction::arrangement);
    let cards = order.expect("an order").cards(row);
    cards.iter().map(|card| card.slot()).collect()
}

/// However many are looked at, all of them are seen at once: in a line where
/// the tray has the room it was measured for.
#[test]
fn the_cards_of_a_tray_stand_as_they_were_measured() {
    let widths = [780.0, 843.0, 917.0, 960.0, 1001.0, 1020.0];
    let seen = (1..=5).flat_map(|count| widths.map(|width| (count, width)));
    for (count, width) in seen {
        let (mut app, few) = scry_in(count, width);
        let laid = few.large.expect("shown as cards");
        let places: Vec<Rect> = (1..=count)
            .map(|n| place_of(&mut app, ObjectId::new(n, 0)))
            .collect();
        let mut lines: Vec<f32> = places.iter().map(|at| at.min.y.round()).collect();
        lines.dedup();
        let expected = (count as usize).div_ceil(laid.across);
        assert_eq!(lines.len(), expected, "{count} in {width}: {places:?}");
        let mut panels = app
            .world_mut()
            .query_filtered::<(&ComputedNode, &UiGlobalTransform), With<TrayPanel>>();
        let (node, at) = panels.single(app.world()).expect("the dialog");
        let dialog = Rect::from_center_size(at.translation, node.size());
        for at in &places {
            assert!(
                at.max.y <= dialog.max.y - 40.0,
                "{count}: {at:?} in {dialog:?}"
            );
        }
    }
}

/// The left button goes down on a card, the pointer moves and lets go.
fn carry(app: &mut App, card: ObjectId, to: Vec2) {
    let from = place_of(app, card).center();
    let world = app.world_mut();
    let window = world
        .query_filtered::<Entity, With<Window>>()
        .single(world)
        .expect("a window");
    let mut cards = world.query::<(Entity, &TrayCard)>();
    let (entity, _) = cards
        .iter(world)
        .find(|(_, it)| it.object == card)
        .expect("the card is shown");
    let location = |position: Vec2| Location {
        target: bevy::camera::NormalizedRenderTarget::Window(
            bevy::window::WindowRef::Entity(window)
                .normalize(None)
                .expect("a window"),
        ),
        position,
    };
    let hit = HitData::new(entity, 0.0, None, None);
    let press = Press {
        button: PointerButton::Primary,
        hit: hit.clone(),
        count: 1,
    };
    world.resource_mut::<Messages<PointerPress>>().clear();
    world.resource_mut::<Messages<PointerMove>>().clear();
    world.write_message(aim(PointerId::Mouse, location(from), press, entity));
    world.write_message(PointerMove {
        entity,
        pointer: Pointer::new(PointerId::Mouse, location(to)),
        hit,
        delta: to - from,
    });
    let mut mouse = ButtonInput::<MouseButton>::default();
    mouse.press(MouseButton::Left);
    world.insert_resource(mouse);
    let mut carried = IntoSystem::into_system(super::super::drag::carry_the_cards);
    carried.initialize(world);
    let _ = carried.run((), world);
    carried.apply_deferred(world);
    world
        .resource_mut::<ButtonInput<MouseButton>>()
        .release(MouseButton::Left);
    let _ = carried.run((), world);
    carried.apply_deferred(world);
}

/// Let go of over the other tray it lies there; over a card, before or behind
/// it by the half it is let go of on; and anywhere else it lies where it lay.
#[test]
fn a_card_is_carried_to_where_it_is_let_go_of() {
    let (mut app, _) = scry(3);
    let id = |n: u32| ObjectId::new(n, 0);
    assert_eq!(lies(&app, TOP), [1, 2, 3]);

    let third = place_of(&mut app, id(3));
    carry(&mut app, id(1), third.center() + Vec2::X * 20.0);
    assert_eq!(lies(&app, TOP), [2, 3, 1], "behind the third");

    carry(&mut app, id(1), Vec2::new(4.0, 4.0));
    assert_eq!(lies(&app, TOP), [2, 3, 1], "beside the dialog");

    let world = app.world_mut();
    let mut trays = world.query::<(&crate::hud::ArrangeTray, &UiGlobalTransform)>();
    let (_, bottom) = trays
        .iter(world)
        .find(|(tray, _)| tray.0 == BOTTOM)
        .expect("a tray for the bottom");
    let bottom = bottom.translation;
    carry(&mut app, id(3), bottom);
    assert_eq!(lies(&app, TOP), [2, 1]);
    assert_eq!(lies(&app, BOTTOM), [3]);
    assert!(app.world().resource::<CardDrag>().takes_the_click());
    let held = app.world().resource::<crate::Duel>();
    let held = held.interaction.as_ref().and_then(Interaction::arrangement);
    assert_eq!(held.expect("an order").held(), None);
}
