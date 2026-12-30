use super::*;
use crate::shellkit::Platform;
use crate::shellkit::header::testing::{bounds, layout_app};
use crate::shellkit::tokens::HIT;
use baylee_client_core::{
    Interaction,
    test_support::{ViewBuilder, token},
};
use baylee_core::ids::{Defender, PlayerId};
use baylee_engine::choice::TargetPrompt;

fn attacking() -> Duel {
    let view = ViewBuilder::new(2)
        .with_battlefield(0, [token(1, 0, "Cat", 1, 1), token(2, 0, "Dog", 2, 2)])
        .build();
    let pending = Pending::ChooseAttackers {
        player: view.seat,
        attackers: view.battlefield.iter().map(|object| object.id).collect(),
        defenders: vec![Defender::Player(PlayerId::new(1))],
        alone: vec![],
        minimum_required: None,
        required: vec![],
        limits: vec![],
    };
    Duel {
        interaction: Some(Interaction::new(pending, view.seat)),
        view: Some(view),
        ..Duel::default()
    }
}

fn targeting() -> Duel {
    let mut duel = attacking();
    let view = duel.view.as_ref().unwrap();
    let pending = Pending::ChooseTargets {
        player: view.seat,
        options: view.battlefield.iter().map(|object| object.id).collect(),
        player_options: vec![],
        min: 1,
        max: 1,
        reason: TargetPrompt::Targets,
    };
    duel.interaction = Some(Interaction::new(pending, view.seat));
    duel
}

fn fitted(duel: &Duel, input: InputClass, size: UVec2) -> (DrawerRevision, f32) {
    let window = Window {
        resolution: bevy::window::WindowResolution::new(size.x, size.y)
            .with_scale_factor_override(1.),
        ..default()
    };
    let ui = crate::hud::scale::fit_scale(size.as_vec2(), Platform::Mobile);
    let mut draft = reading(
        duel,
        Lang::De,
        &crate::cardtext::CardTexts::default(),
        &mut ForecastCache::default(),
    );
    draft.fit(&window, Some(&UiScale(ui)), default(), input, duel);
    (draft, ui)
}

#[test]
fn a_touch_sheet_keeps_both_the_card_and_the_action_visible_at_phone_scale() {
    for duel in [Box::new(attacking()), Box::new(targeting())] {
        for size in [UVec2::new(844, 390), UVec2::new(640, 360)] {
            phone_controls(&duel, size);
        }
    }
}

fn phone_controls(duel: &Duel, size: UVec2) {
    let (draft, ui) = fitted(duel, InputClass::Touch, size);
    let canvas = size.as_vec2() / ui;
    let (mut app, fonts) = layout_app();
    let mut commands = app.world_mut().commands();
    let frame = commands
        .spawn(Node {
            width: px(canvas.x),
            height: px(canvas.y),
            ..default()
        })
        .id();
    let root = commands.spawn(root_node()).id();
    commands.entity(frame).add_child(root);
    let panel = spawn_panel(&mut commands, root, None);
    commands.entity(panel).insert(UiTransform::default());
    let body = cards::bounded_body(&mut commands, panel, &draft, true);
    fill_panel(&mut commands, &fonts, Lang::De, (&draft, duel), body, None);
    app.world_mut().flush();
    for _ in 0..3 {
        app.update();
    }
    let world = app.world_mut();
    let sheet = bounds(world, panel);
    assert!(sheet.min.y >= 0. && sheet.max.y < canvas.y);
    let mut taps = world.query_filtered::<Entity, Or<(With<ChoiceButton>, With<MenuButton>)>>();
    for entity in taps.iter(world) {
        let rect = bounds(world, entity);
        let area = rect.size() * ui;
        assert!(
            area.min_element() >= HIT,
            "finger target {area:?} at {size:?}"
        );
        assert!(
            rect.min.x >= sheet.min.x && rect.max.x <= sheet.max.x,
            "{rect:?}"
        );
    }
    let mut previews = world.query::<(Entity, &ChoiceButton, &ChoicePreview)>();
    assert_eq!(previews.iter(world).count(), 2);
    for (entity, choice, preview) in previews.iter(world) {
        let rect = bounds(world, entity);
        assert!(
            sheet.contains(rect.min) && sheet.contains(rect.max),
            "card {rect:?} in {sheet:?} at {size:?}"
        );
        assert_eq!(
            crate::choices::preview_object(duel, choice.index),
            Some(preview.object)
        );
    }
    for phrase in [Phrase::ChoiceTap, Phrase::ChoiceHold] {
        let mut words = world.query::<(Entity, &Text, &Pickable)>();
        let (entity, _, pick) = words
            .iter(world)
            .find(|(_, text, _)| text.0 == phrase.text(Lang::De))
            .expect("visible help");
        let rect = bounds(world, entity);
        assert!(sheet.contains(rect.min) && sheet.contains(rect.max));
        assert!(!pick.is_hoverable && !pick.should_block_lower);
    }
}

#[test]
fn a_gesture_is_only_suggested_on_touch_and_with_an_actual_card() {
    let duel = targeting();
    let size = UVec2::new(844, 390);
    let (mouse, _) = fitted(&duel, InputClass::Pointer, size);
    let (mut finger, _) = fitted(&duel, InputClass::Touch, size);
    let mut world = World::new();
    let fonts = UiFonts::default();
    let mut help = |draft: &DrawerRevision| draft.gestures(&mut world.commands(), &fonts, Lang::De);
    assert!(help(&mouse).is_none());
    assert!(help(&finger).is_some());
    // With a controller in hand the same sheet says nothing of a finger, and
    // says it again when the finger is back.
    finger.by_pad = true;
    assert!(help(&finger).is_none());
    finger.by_pad = false;
    assert!(help(&finger).is_some());
    finger.faces.clear();
    assert!(help(&finger).is_none());
}

#[test]
fn filtering_a_retarget_uses_the_same_decision_guard_as_choosing_its_card() {
    let mut duel = targeting();
    let view = duel.view.as_ref().unwrap();
    let mut pending = duel.interaction.as_ref().unwrap().pending().clone();
    if let Pending::ChooseTargets { reason, .. } = &mut pending {
        *reason = TargetPrompt::Retarget {
            current: baylee_client_core::test_support::target(view.battlefield[0].id),
            index: 0,
            of: 1,
        };
    }
    duel.interaction = Some(Interaction::new(pending, view.seat));
    duel.target_filter = Some(view.seat);
    let (draft, _) = fitted(&duel, InputClass::Touch, UVec2::new(844, 390));
    assert!(draft.decision_id.is_some() && !draft.seat_filters.is_empty());
    let mut world = World::new();
    let body = world.spawn(Node::default()).id();
    fill_panel(
        &mut world.commands(),
        &UiFonts::default(),
        Lang::De,
        (&draft, &duel),
        body,
        None,
    );
    world.flush();
    let mut buttons = world.query::<&ChoiceButton>();
    let clear = buttons
        .iter(&world)
        .find(|button| button.index == baylee_client_core::targeting::filter_index(None))
        .expect("all seats");
    assert_eq!(clear.decision_id, draft.decision_id);
}
