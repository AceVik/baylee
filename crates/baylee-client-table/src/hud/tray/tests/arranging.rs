//! The trays of an order, laid out.

use super::super::few::{self, Few, Shows};
use super::*;
use crate::hud::HudRoot;
use baylee_client_core::Interaction;
use baylee_core::ids::PlayerId;
use baylee_engine::choice::{ArrangePile, ArrangePlace, ArrangePrompt, Pending};
use bevy::ui::UiGlobalTransform;

/// A scry of `count` cards in a dialog `width` wide, laid out.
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
    app.insert_resource(duel);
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
        let mut lists = app
            .world_mut()
            .query_filtered::<&ComputedNode, With<TrayScroll>>();
        let list = lists.single(app.world()).expect("the list");
        assert!(
            list.content_size().y <= list.size().y + 0.5,
            "{count} in {width}: {} high in {}",
            list.content_size().y,
            list.size().y
        );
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
