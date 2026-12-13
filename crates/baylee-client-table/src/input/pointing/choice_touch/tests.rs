use super::*;
use baylee_core::ids::PlayerId;
use baylee_engine::choice::{Pending, TargetPrompt};
use bevy::input::touch::{TouchInput, TouchPhase, touch_screen_input_system};
use bevy::picking::{
    backend::HitData,
    pointer::{Location, PointerButton},
};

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
        .add_systems(Update, crate::input::pointer_hover);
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
    let hit = HitData::new(Entity::PLACEHOLDER, 0., None, None);
    let mut map = app.world_mut().resource_mut::<HoverMap>();
    if matches!(phase, TouchPhase::Ended) {
        map.remove(&FINGER);
    } else {
        map.entry(FINGER).or_default().insert(tile, hit);
    }
    app.world_mut().write_message(TouchInput {
        phase,
        id: 4,
        window: Entity::PLACEHOLDER,
        force: None,
        position: Vec2::new(180., y),
    });
    app.update();
}

fn release(app: &mut App, tile: Entity, duration: Duration) {
    app.world_mut().write_message(crate::test_pointer::aim(
        FINGER,
        Location {
            target: bevy::camera::NormalizedRenderTarget::TextureView(
                bevy::camera::ManualTextureViewHandle(1),
            ),
            position: Vec2::new(180., 150.),
        },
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
