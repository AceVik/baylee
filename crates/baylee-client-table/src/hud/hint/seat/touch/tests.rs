use super::{Duel, Hint, HintSeat, PlayerId, TouchCard};
use crate::hud::{PlateTab, PlayerTab, UiFonts, hint::seat};
use baylee_client_core::{Interaction, layout::TableLayout, test_support::ViewBuilder};
use baylee_engine::choice::{Pending, TargetPrompt};
use bevy::input::touch::{TouchInput, TouchPhase, touch_screen_input_system};
use bevy::picking::{
    backend::HitData,
    hover::HoverMap,
    pointer::{Location, PointerButton, PointerId},
};
use bevy::prelude::*;
use std::time::Duration;

const ID: u64 = 7;
const TAP: Duration = Duration::from_millis(63);

fn table(targeting: bool) -> (App, Entity, Entity) {
    let player = PlayerId::new(0);
    let other = PlayerId::new(1);
    let interaction = targeting.then(|| {
        Interaction::new(
            Pending::ChooseTargets {
                player,
                options: vec![],
                player_options: vec![other],
                min: 1,
                max: 1,
                reason: TargetPrompt::Targets,
            },
            player,
        )
    });
    let mut app = crate::input::tests::pointer_app(Duel {
        interaction,
        view: Some(ViewBuilder::new(3).build()),
        layout: Some(TableLayout::new(
            &[player, other, PlayerId::new(2)],
            1.8,
            None,
        )),
        ..default()
    });
    app.init_resource::<Touches>()
        .init_resource::<Time<Real>>()
        .init_resource::<TouchCard>()
        .init_resource::<HoverMap>()
        .init_resource::<seat::Request>()
        .init_resource::<UiFonts>()
        .add_message::<TouchInput>()
        .add_systems(PreUpdate, touch_screen_input_system)
        .add_systems(Update, seat::sync.after(crate::input::pointer));
    let plate = app
        .world_mut()
        .spawn((
            PlateTab { player: other },
            Hint("Plate".into()),
            HintSeat(other),
        ))
        .id();
    let mut chips = [Entity::PLACEHOLDER; 3];
    for (chip, player) in chips.iter_mut().zip([player, other, PlayerId::new(2)]) {
        *chip = app
            .world_mut()
            .spawn((
                PlayerTab { player },
                Hint("Player".into()),
                HintSeat(player),
            ))
            .id();
    }
    (app, plate, chips[1])
}

fn touch(app: &mut App, target: Entity, phase: TouchPhase, y: f32) {
    let mut map = app.world_mut().resource_mut::<HoverMap>();
    let finger = PointerId::Touch(ID);
    if matches!(phase, TouchPhase::Ended) {
        map.remove(&finger);
    } else {
        map.entry(finger)
            .or_default()
            .insert(target, HitData::new(Entity::PLACEHOLDER, 0., None, None));
    }
    app.world_mut().write_message(TouchInput {
        phase,
        id: ID,
        window: Entity::PLACEHOLDER,
        force: None,
        position: Vec2::new(90., y),
    });
    app.update();
}

fn click(app: &mut App, target: Entity, duration: Duration) {
    app.world_mut().write_message(crate::test_pointer::aim(
        PointerId::Touch(ID),
        Location {
            target: bevy::camera::NormalizedRenderTarget::TextureView(
                bevy::camera::ManualTextureViewHandle(1),
            ),
            position: Vec2::new(90., 100.),
        },
        crate::test_pointer::Click {
            button: PointerButton::Primary,
            hit: HitData::new(Entity::PLACEHOLDER, 0., None, None),
            duration,
            count: 1,
        },
        target,
    ));
    touch(app, target, TouchPhase::Ended, 100.);
}

fn hit(app: &mut App, control: &str) {
    let target = app
        .world_mut()
        .query::<(Entity, &Name, &Pickable)>()
        .iter(app.world())
        .find(|(_, name, _)| name.as_str() == control)
        .map(|(e, _, pick)| {
            assert!(pick.is_hoverable && pick.should_block_lower);
            e
        })
        .expect("a single touch control");
    click(app, target, TAP);
}

fn visible(app: &mut App) -> Option<PlayerId> {
    let mut panels = app.world_mut().query::<&seat::Panel>();
    let mut iter = panels.iter(app.world());
    let seat = iter.next().map(|panel| panel.plate.player);
    assert!(iter.next().is_none());
    seat
}

#[test]
fn hold_pins_before_release_and_browsing_is_neither_a_target_nor_a_camera_change() {
    let (mut app, plate, chip) = table(true);
    for target in [plate, chip] {
        touch(&mut app, target, TouchPhase::Started, 100.);
        assert_eq!(visible(&mut app), None);
        app.world_mut()
            .resource_mut::<Time<Real>>()
            .advance_by(crate::touch::HOLD);
        app.update();
        assert_eq!(visible(&mut app), Some(PlayerId::new(1)));
        click(&mut app, target, crate::touch::HOLD);
        assert_eq!(visible(&mut app), Some(PlayerId::new(1)));
        hit(&mut app, "SeatDetailsNext");
        assert_eq!(visible(&mut app), Some(PlayerId::new(2)));
        hit(&mut app, "SeatDetailsNext");
        assert_eq!(visible(&mut app), Some(PlayerId::new(0)));
        hit(&mut app, "SeatDetailsPrevious");
        assert_eq!(visible(&mut app), Some(PlayerId::new(2)));
        hit(&mut app, "SeatDetailsClose");
        assert_eq!(visible(&mut app), None);
        let duel = app.world().resource::<Duel>();
        assert_eq!(duel.interaction.as_ref().unwrap().pick_count(), 0);
        assert!(duel.visiting.is_none() && duel.outbox().is_empty());
    }
    for (target, expected) in [(plate, 1), (chip, 0)] {
        click(&mut app, target, TAP);
        assert_eq!(visible(&mut app), None);
        let duel = app.world().resource::<Duel>();
        assert_eq!(duel.interaction.as_ref().unwrap().pick_count(), expected);
        assert!(duel.visiting.is_none());
    }
}

#[test]
fn a_stationary_hold_survives_new_chip_ink_and_priority_updates() {
    let (mut app, _, chip) = table(true);
    let text = app.world_mut().spawn(ChildOf(chip)).id();
    touch(&mut app, text, TouchPhase::Started, 100.);
    app.world_mut().despawn(text);
    app.world_mut().resource_mut::<HoverMap>().clear();
    app.world_mut()
        .resource_mut::<Duel>()
        .view
        .as_mut()
        .unwrap()
        .seq += 1;
    app.world_mut()
        .resource_mut::<Time<Real>>()
        .advance_by(crate::touch::HOLD);
    app.update();
    assert_eq!(visible(&mut app), Some(PlayerId::new(1)));
    click(&mut app, chip, crate::touch::HOLD);
    assert_eq!(visible(&mut app), Some(PlayerId::new(1)));
    assert_eq!(
        app.world()
            .resource::<Duel>()
            .interaction
            .as_ref()
            .unwrap()
            .pick_count(),
        0
    );
}

#[test]
fn ordinary_tap_opens_a_plate_and_a_chip_still_visits_the_seat() {
    let (mut app, plate, chip) = table(false);
    click(&mut app, plate, TAP);
    assert_eq!(visible(&mut app), Some(PlayerId::new(1)));
    app.world_mut().despawn(plate);
    app.update();
    assert_eq!(visible(&mut app), Some(PlayerId::new(1)));
    hit(&mut app, "SeatDetailsShade");
    assert_eq!(visible(&mut app), None);
    click(&mut app, chip, TAP);
    assert_eq!(
        app.world().resource::<Duel>().visiting,
        Some(PlayerId::new(1))
    );
    click(&mut app, chip, TAP);
    assert!(app.world().resource::<Duel>().visiting.is_none());
}

#[test]
fn an_interrupted_press_cannot_target_a_player_after_a_swipe_or_a_new_view() {
    let (mut app, plate, chip) = table(true);
    touch(&mut app, plate, TouchPhase::Started, 100.);
    touch(&mut app, plate, TouchPhase::Moved, 133.);
    click(&mut app, plate, TAP);
    assert_eq!(visible(&mut app), None);
    touch(&mut app, chip, TouchPhase::Started, 100.);
    app.world_mut()
        .resource_mut::<Duel>()
        .view
        .as_mut()
        .unwrap()
        .seq += 1;
    click(&mut app, chip, TAP);
    assert_eq!(visible(&mut app), None);
    let duel = app.world().resource::<Duel>();
    assert_eq!(duel.interaction.as_ref().unwrap().pick_count(), 0);
}
