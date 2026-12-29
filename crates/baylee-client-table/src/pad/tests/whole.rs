//! The whole table under a controller: its shelf, its sheets and its menus as
//! they are drawn and laid out, with the systems that a key and a click go to.
//! What goes in are a controller's buttons, and what comes out is what is sent
//! to the game.

use baylee_engine::choice::{Pending, PlayerAction};
use bevy::camera::{ComputedCameraValues, RenderTargetInfo};
use bevy::window::WindowResolution;

use super::super::reach::{Reached, Zone, found};
use super::*;
use crate::hud;

/// A window as a desk has it, in which nothing is scaled.
const SIZE: UVec2 = UVec2::new(1600, 1000);

/// Everything the table draws in the interface, and a controller.
pub(super) fn whole(duel: Duel) -> Bench {
    let (mut app, fonts) = crate::shellkit::header::testing::layout_app();
    crate::ui_button::install(&mut app);
    app.add_plugins(bevy::state::app::StatesPlugin)
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            FRAME,
        )))
        .insert_state(DuelPhase::Playing);
    hud::lay_the_bar(&mut app, duel);
    app.insert_resource(fonts)
        .init_resource::<OuterKeys>()
        .init_resource::<Hands>()
        .init_resource::<InputClass>()
        .init_resource::<crate::table::CameraRig>()
        .init_resource::<crate::input::TrayGlide>()
        .init_resource::<bevy::input_focus::InputFocus>()
        .add_systems(
            PreUpdate,
            hands::follow_the_input.after(bevy::input::InputSystems),
        )
        .add_systems(
            Update,
            (
                (crate::input::keyboard, crate::input::pointer)
                    .chain()
                    .before(hud::sync_overlay),
                (hud::sync_granted_sheet, hud::dungeonmap::sheet::sync).after(hud::sync_overlay),
            ),
        )
        .add_systems(PostUpdate, show_what_is_not_hidden);
    install(&mut app);
    let window = app
        .world_mut()
        .spawn((
            Window {
                resolution: WindowResolution::new(SIZE.x, SIZE.y).with_scale_factor_override(1.0),
                ..default()
            },
            PrimaryWindow,
        ))
        .id();
    let target_info = Some(RenderTargetInfo {
        physical_size: SIZE,
        scale_factor: 1.0,
    });
    app.world_mut().spawn((
        Camera2d,
        bevy::ui::IsDefaultUiCamera,
        Camera {
            computed: ComputedCameraValues {
                target_info,
                ..default()
            },
            ..default()
        },
    ));
    Bench::with_a_pad(app, window)
}

/// Bevy hands visibility down with its renderer, which is not here.
fn show_what_is_not_hidden(mut nodes: Query<(&Visibility, &mut InheritedVisibility)>) {
    for (own, mut seen) in &mut nodes {
        seen.set_if_neq(if *own == Visibility::Hidden {
            InheritedVisibility::HIDDEN
        } else {
            InheritedVisibility::VISIBLE
        });
    }
}

impl Bench {
    /// The game asks, on a table that has stood for a while.
    pub(super) fn asks(&mut self, question: Pending) {
        let mut duel = self.app.world_mut().resource_mut::<Duel>();
        duel.receive_choice(question);
        self.wait(12);
    }

    /// Presses these one after another, as slowly as a hand does.
    pub(super) fn plays(&mut self, buttons: &[PadButton]) {
        for button in buttons {
            self.press(*button);
            self.wait(9);
        }
    }

    /// What was sent to the game.
    pub(super) fn sent(&self) -> Vec<PlayerAction> {
        self.app.world().resource::<Duel>().outbox().to_vec()
    }

    /// How strongly the ring and the sending button's signs are drawn.
    pub(super) fn drawn(&mut self) -> (Vec<f32>, Vec<f32>) {
        use crate::pad::overlay::{Ring, Sign};
        let world = self.app.world_mut();
        let ring = world
            .query_filtered::<&BorderColor, With<Ring>>()
            .iter(world)
            .map(|edge| edge.top.alpha())
            .collect();
        let family = world.resource::<Pads>().family().expect("one is in hand");
        let send = crate::pad::sign((family, *world.resource()), Action::Confirm);
        let signs = world
            .query::<(&Text, &TextColor, &Sign)>()
            .iter(world)
            .filter(|(text, ..)| Some(&text.0) == send.as_ref())
            .map(|(_, ink, sign)| ink.0.alpha() / sign.0.alpha())
            .collect();
        (ring, signs)
    }

    /// The part of the table the ring is in and the words it stands on.
    pub(super) fn reads(&mut self) -> Option<String> {
        let at = self.app.world().resource::<Reached>().0?;
        Some(self.words(at.zone, at.control))
    }

    /// Everything the ring can go to, by its words.
    pub(super) fn offers(&mut self) -> Vec<String> {
        let all = self.app.world_mut().run_system_cached(found);
        let all = all.expect("the table is drawn");
        all.into_iter()
            .map(|(zone, control)| self.words(zone, control))
            .collect()
    }

    fn words(&mut self, zone: Zone, control: Entity) -> String {
        let world = self.app.world_mut();
        let mut within = world.query::<&Children>();
        let mut words = world.query::<&Text>();
        let (within, words) = (within.query(world), words.query(world));
        let all = std::iter::once(control).chain(within.iter_descendants(control));
        let said: Vec<_> = all
            .filter_map(|entity| words.get(entity).ok())
            .map(|text| text.0.as_str())
            .collect();
        format!("{}: {}", zone.name(), said.join(" "))
    }
}
