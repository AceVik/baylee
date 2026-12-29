use super::*;
use crate::ui_button::TOUCH_HOLD as HOLD;
use baylee_core::ids::PlayerId;
use baylee_engine::choice::{Pending, TargetPrompt};
use bevy::input::touch::{TouchInput, TouchPhase, touch_screen_input_system};
use bevy::picking::{
    backend::HitData,
    pointer::{Location, PointerButton},
};
use std::time::Duration;

const FINGER: PointerId = PointerId::Touch(4);

fn app_with_card() -> (App, Entity) {
    let player = PlayerId::new(0);
    let card = ObjectId::new(7, 0);
    let interaction = Interaction::new(
        Pending::ChooseTargets {
            player,
            options: vec![card],
            player_options: vec![],
            min: 1,
            max: 1,
            reason: TargetPrompt::Targets,
        },
        player,
    );
    let button = ChoiceButton {
        decision_id: interaction.decision_id(),
        index: 0,
    };
    let mut app = crate::input::tests::pointer_app(Duel {
        interaction: Some(interaction),
        ..default()
    });
    app.init_resource::<Touches>()
        .init_resource::<Time<Real>>()
        .init_resource::<HoverMap>()
        .insert_resource(UiScale(1.5))
        .add_message::<TouchInput>()
        .add_message::<PointerOver>()
        .add_message::<PointerOut>()
        .add_message::<bevy::window::CursorMoved>()
        .add_systems(PreUpdate, touch_screen_input_system)
        .add_systems(
            Update,
            crate::input::pointer_hover.before(crate::input::pointer),
        );
    let tile = app
        .world_mut()
        .spawn((
            button,
            ChoicePreview { object: card },
            ComputedNode {
                size: Vec2::new(276., 136.),
                inverse_scale_factor: 1. / 3.,
                ..default()
            },
            UiGlobalTransform::from(bevy::math::Affine2::from_translation(Vec2::new(400., 300.))),
        ))
        .id();
    (app, tile)
}

fn touch(app: &mut App, tile: Entity, phase: TouchPhase, y: f32) {
    touch_at(app, tile, phase, Vec2::new(180., y));
}

fn touch_at(app: &mut App, tile: Entity, phase: TouchPhase, position: Vec2) {
    let hit = HitData::new(Entity::PLACEHOLDER, 0., None, None);
    let mut map = app.world_mut().resource_mut::<HoverMap>();
    map.remove(&FINGER);
    if !matches!(phase, TouchPhase::Ended | TouchPhase::Canceled) {
        map.entry(FINGER).or_default().insert(tile, hit);
    }
    app.world_mut().write_message(TouchInput {
        phase,
        id: 4,
        window: Entity::PLACEHOLDER,
        force: None,
        position,
    });
    app.update();
}

fn location() -> Location {
    Location {
        target: bevy::camera::NormalizedRenderTarget::TextureView(
            bevy::camera::ManualTextureViewHandle(1),
        ),
        position: Vec2::new(180., 150.),
    }
}

fn release(app: &mut App, tile: Entity, duration: Duration) {
    app.world_mut().write_message(crate::test_pointer::aim(
        FINGER,
        location(),
        crate::test_pointer::Click {
            button: PointerButton::Primary,
            hit: HitData::new(Entity::PLACEHOLDER, 0., None, None),
            duration,
            count: 1,
        },
        tile,
    ));
    touch(app, tile, TouchPhase::Ended, 150.);
}

fn row(app: &mut App, stack: bool) -> Entity {
    let mut entity = app.world_mut().spawn(HandCardVisual {
        object: ObjectId::new(7, 0),
    });
    if stack {
        entity.insert(StackRowCard);
    } else {
        entity.insert(crate::hud::HandRowCard);
    }
    entity.id()
}

fn untouched(app: &App) {
    let duel = app.world().resource::<Duel>();
    assert!(duel.hovered.is_none());
    assert!(duel.outbox.is_empty());
    assert_eq!(duel.interaction.as_ref().unwrap().selected().count(), 0);
    assert!(app.world().resource::<Touched>().swallowed_tap().is_none());
}

#[test]
fn a_slide_while_reading_turns_only_that_print_without_choosing_or_scrolling() {
    use crate::flip::{Flip, Side};
    let object = ObjectId::new(7, 0);
    for stack in [false, true] {
        let (mut app, other) = app_with_card();
        let card = row(&mut app, stack);
        app.init_resource::<Time>()
            .init_resource::<ButtonInput<KeyCode>>()
            .add_systems(Update, crate::flip::turn.after(crate::input::pointer_hover));
        app.world_mut()
            .resource_mut::<crate::prefs::Prefs>()
            .edit()
            .reduce_motion = true;
        let mut frame = |id| {
            app.world_mut()
                .spawn((
                    Flip::default(),
                    UiTransform::default(),
                    crate::touch::ReadSide(id),
                    children![
                        (Side::Front, Node::default()),
                        (Side::Back, Node::default())
                    ],
                ))
                .id()
        };
        let own = frame(object);
        let unrelated = frame(ObjectId::new(9, 0));
        touch(&mut app, card, TouchPhase::Started, 150.);
        app.world_mut()
            .resource_mut::<Time<Real>>()
            .advance_by(HOLD);
        app.update();
        assert_eq!(app.world().resource::<Duel>().hovered, Some(object));
        // Showing the preview rebuilds the HUD, and a slide can already
        // be over a different card when the replacement entity appears.
        app.world_mut().entity_mut(card).despawn();
        let card = row(&mut app, stack);
        for (x, turned) in [(116., true), (155., true), (174., false)] {
            touch_at(&mut app, other, TouchPhase::Moved, Vec2::new(x, 150.));
            let duel = app.world().resource::<Duel>();
            assert_eq!(duel.hovered, Some(object));
            assert!(duel.hand_scroll.abs() < f32::EPSILON);
            assert_eq!(app.world().get::<Flip>(own).unwrap().turn > 0.5, turned);
            assert!(app.world().get::<Flip>(unrelated).unwrap().turn < f32::EPSILON);
        }
        release(&mut app, card, HOLD);
        untouched(&app);
        touch(&mut app, card, TouchPhase::Started, 150.);
        release(&mut app, card, Duration::from_millis(70));
        let duel = app.world().resource::<Duel>();
        assert_eq!(duel.interaction.as_ref().unwrap().selected().count(), 1);
    }
}

#[test]
fn a_card_changing_zones_during_a_hold_cannot_keep_or_transfer_the_preview() {
    let (mut app, _) = app_with_card();
    let hand = row(&mut app, false);
    touch(&mut app, hand, TouchPhase::Started, 150.);
    app.world_mut()
        .resource_mut::<Time<Real>>()
        .advance_by(HOLD);
    app.update();
    assert!(app.world().resource::<Duel>().hovered.is_some());
    app.world_mut().entity_mut(hand).despawn();
    let stack = row(&mut app, true);
    touch(&mut app, stack, TouchPhase::Moved, 150.);
    untouched(&app);
    release(&mut app, stack, Duration::from_millis(100));
    untouched(&app);
}

#[test]
fn dragging_before_the_hold_scrolls_only_the_hand_and_never_taps_on_return() {
    for stack in [false, true] {
        let (mut app, _) = app_with_card();
        let card = row(&mut app, stack);
        touch(&mut app, card, TouchPhase::Started, 150.);
        touch_at(&mut app, card, TouchPhase::Moved, Vec2::new(120., 150.));
        let expected = if stack { 0. } else { 40. };
        assert!((app.world().resource::<Duel>().hand_scroll - expected).abs() < 0.01);
        touch(&mut app, card, TouchPhase::Moved, 150.);
        release(&mut app, card, Duration::from_millis(70));
        untouched(&app);
    }
}

#[test]
fn a_stack_swipe_spends_only_the_remaining_distance_on_the_list() {
    use crate::hud::{
        Scrolls,
        stack::{StackTextBox, StackTextRow},
    };
    let (mut app, _) = app_with_card();
    let card = row(&mut app, true);
    let surface = |height| {
        (
            ScrollPosition::default(),
            ComputedNode {
                size: Vec2::new(200., 100.),
                content_size: Vec2::new(200., height),
                inverse_scale_factor: 1.,
                ..default()
            },
        )
    };
    let body = app.world_mut().spawn((Scrolls, surface(230.))).id();
    let text_box = app
        .world_mut()
        .spawn((
            StackTextBox {
                object: ObjectId::new(7, 0),
            },
            surface(124.),
        ))
        .id();
    app.world_mut()
        .entity_mut(card)
        .insert((ChildOf(body), StackTextRow { text_box }));
    touch(&mut app, card, TouchPhase::Started, 210.);
    touch(&mut app, card, TouchPhase::Moved, 150.);
    release(&mut app, card, Duration::from_millis(70));
    untouched(&app);
    let offset = |app: &App, e| app.world().get::<ScrollPosition>(e).unwrap().y;
    assert!((offset(&app, text_box) - 24.).abs() < 0.01);
    assert!((offset(&app, body) - 16.).abs() < 0.01);

    // Once reading, even a vertical movement cannot move the panel.
    touch(&mut app, card, TouchPhase::Started, 210.);
    app.world_mut()
        .resource_mut::<Time<Real>>()
        .advance_by(HOLD);
    app.update();
    touch(&mut app, card, TouchPhase::Moved, 150.);
    assert!(app.world().resource::<Duel>().hovered.is_some());
    assert!((offset(&app, body) - 16.).abs() < 0.01);
    // Slid upwards it shows the card's words, until it is let go.
    assert!(app.world().resource::<Touched>().reading.text());
    touch(&mut app, card, TouchPhase::Moved, 200.);
    assert!(!app.world().resource::<Touched>().reading.text());
    touch(&mut app, card, TouchPhase::Moved, 150.);
    release(&mut app, card, HOLD);
    assert!(!app.world().resource::<Touched>().reading.text());
    untouched(&app);
}

#[test]
fn a_second_finger_cancels_the_preview_and_both_releases_are_consumed() {
    let (mut app, tile) = app_with_card();
    touch(&mut app, tile, TouchPhase::Started, 150.);
    app.world_mut()
        .resource_mut::<Time<Real>>()
        .advance_by(HOLD);
    app.update();
    assert!(app.world().resource::<Duel>().hovered.is_some());
    for phase in [TouchPhase::Started, TouchPhase::Ended] {
        app.world_mut().write_message(TouchInput {
            phase,
            id: 8,
            window: Entity::PLACEHOLDER,
            force: None,
            position: Vec2::new(300., 200.),
        });
        app.update();
        untouched(&app);
        let touched = app.world().resource::<Touched>();
        assert!(touched.reading.blocked(FINGER));
        assert!(touched.reading.blocked(PointerId::Touch(8)));
    }
    release(&mut app, tile, Duration::from_millis(60));
    untouched(&app);
}

#[test]
fn rebuilding_a_hand_or_stack_while_reading_cannot_synthesise_a_tap() {
    for stack in [false, true] {
        let (mut app, _) = app_with_card();
        app.add_message::<PointerPress>()
            .add_message::<PointerRelease>()
            .add_systems(
                Update,
                crate::touch::watch_the_finger.before(crate::input::pointer),
            );
        let card = row(&mut app, stack);
        app.world_mut().write_message(crate::test_pointer::aim(
            FINGER,
            location(),
            crate::test_pointer::Press {
                button: PointerButton::Primary,
                hit: HitData::new(card, 0., None, None),
                count: 1,
            },
            card,
        ));
        touch(&mut app, card, TouchPhase::Started, 150.);
        app.world_mut()
            .resource_mut::<Time<Real>>()
            .advance_by(HOLD);
        app.update();
        app.world_mut().entity_mut(card).despawn();
        let next = row(&mut app, stack);
        app.world_mut().write_message(crate::test_pointer::aim(
            FINGER,
            location(),
            crate::test_pointer::Release {
                button: PointerButton::Primary,
                hit: HitData::new(next, 0., None, None),
            },
            next,
        ));
        // No PointerClick because the entity changed. A regular short tap
        // would now be recovered by the release-over-same-object fallback.
        touch(&mut app, next, TouchPhase::Ended, 150.);
        untouched(&app);
    }
}

#[test]
fn a_hold_uses_the_whole_tile_as_its_anchor_and_only_a_short_tap_selects() {
    let (mut app, tile) = app_with_card();
    touch(&mut app, tile, TouchPhase::Started, 150.);
    assert!(app.world().resource::<Duel>().hovered.is_none());
    app.world_mut()
        .resource_mut::<Time<Real>>()
        .advance_by(HOLD);
    app.update();
    let duel = app.world().resource::<Duel>();
    assert_eq!(duel.hovered, Some(ObjectId::new(7, 0)));
    let Some(HoverSpot::Card(rect)) = duel.hovered_at else {
        panic!("no tile anchor")
    };
    assert_eq!(rect.center(), Vec2::new(200., 150.));
    assert_eq!(rect.size(), Vec2::new(138., 68.));
    release(&mut app, tile, HOLD);
    let duel = app.world().resource::<Duel>();
    assert!(duel.hovered.is_none());
    assert_eq!(duel.interaction.as_ref().unwrap().selected().count(), 0);
    touch(&mut app, tile, TouchPhase::Started, 150.);
    release(&mut app, tile, Duration::from_millis(70));
    let duel = app.world().resource::<Duel>();
    assert_eq!(duel.interaction.as_ref().unwrap().selected().count(), 1);
    assert!(duel.outbox.is_empty());
}

#[test]
fn holding_a_battlefield_pile_inspects_and_pages_without_choosing_a_target() {
    use baylee_client_core::test_support::{ViewBuilder, token};
    let (mut app, _) = app_with_card();
    let mut duel = app.world_mut().resource_mut::<Duel>();
    duel.view = Some(
        ViewBuilder::new(8)
            .with_battlefield(0, (7..=19).map(|id| token(id, 0, "Soldier", 1, 1)))
            .build(),
    );
    crate::rebuild_board(&mut duel);
    let layout = duel.layout.clone();
    let anchor = ObjectId::new(7, 0);
    let tile = app
        .world_mut()
        .spawn(CardVisual {
            object: anchor,
            count: 13,
        })
        .id();
    for (last, count) in [(Some(12), 8), (Some(17), 8), (Some(19), 11), (None, 13)] {
        touch(&mut app, tile, TouchPhase::Started, 150.);
        app.world_mut()
            .resource_mut::<Time<Real>>()
            .advance_by(HOLD);
        app.update();
        assert_eq!(app.world().resource::<Duel>().hovered, Some(anchor));
        release(&mut app, tile, HOLD);
        let duel = app.world().resource::<Duel>();
        assert_eq!(
            duel.permanent_fan
                .as_ref()
                .and_then(baylee_client_core::board::PermanentFan::last),
            last.map(|id| ObjectId::new(id, 0))
        );
        assert_eq!(
            duel.board.as_ref().unwrap().group(anchor).unwrap().count(),
            count
        );
        assert_eq!(duel.layout, layout);
        assert_eq!(duel.interaction.as_ref().unwrap().selected().count(), 0);
        assert!(duel.outbox.is_empty() && duel.hovered.is_none());
    }
}

#[test]
fn swipes_and_stale_buttons_do_not_change_the_draft() {
    let (mut app, tile) = app_with_card();
    touch(&mut app, tile, TouchPhase::Started, 175.);
    touch(&mut app, tile, TouchPhase::Moved, 150.);
    release(&mut app, tile, Duration::from_millis(90));
    assert_eq!(
        app.world()
            .resource::<Duel>()
            .interaction
            .as_ref()
            .unwrap()
            .selected()
            .count(),
        0
    );
    app.world_mut().entity_mut(tile).insert(ChoicePreview {
        object: ObjectId::new(8, 0),
    });
    crate::input::tests::click(&mut app, tile);
    assert_eq!(
        app.world()
            .resource::<Duel>()
            .interaction
            .as_ref()
            .unwrap()
            .selected()
            .count(),
        0
    );
}
