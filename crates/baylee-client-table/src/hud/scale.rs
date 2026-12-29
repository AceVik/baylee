//! The table's half of the one UI coordinate space: the system that applies
//! the desktop canvas fit and, at a table, the big-screen step. The space
//! itself (the minimum canvas, the step, the window in UI units) is the kit's
//! `scale`, re-exported here at its old path.

pub use baylee_client_kit::scale::*;

use crate::DuelPhase;
use crate::shellkit::{InputClass, Platform};
use bevy::prelude::*;
use bevy::text::TextLayoutInfo;
use bevy::ui::ComputedUiRenderTargetInfo;

// PLATFORM(android): the camera cutout and the tick under a finger, asked of the system.
#[cfg(target_os = "android")]
pub(crate) mod android;

/// Maximum inset on each axis, in physical pixels.
/// The scene, picking and the projection keep the entire window.
#[derive(Resource, Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct SafeEdges(UVec2);

impl SafeEdges {
    // PLATFORM(mobile): only a phone's screen has a cutout.
    #[cfg(any(test, target_os = "android", target_os = "ios"))]
    pub(crate) fn from_cutout(left: u32, top: u32, right: u32, bottom: u32) -> Self {
        Self(UVec2::new(left.max(right), top.max(bottom)))
    }

    /// Margin in Bevy UI units. Clamp stale insets during
    /// surface recreation so that the layout always has positive dimensions.
    #[must_use]
    pub fn margin(self, window: &Window, scale: f32) -> Vec2 {
        self.0.min(window.physical_size() / 4).as_vec2()
            / (window.scale_factor() * scale.max(f32::EPSILON))
    }

    /// Keep the camera cutout symmetric in landscape. The iPhone home
    /// indicator only consumes space below the content.
    #[must_use]
    pub fn content_size(size: Vec2, margin: Vec2) -> Vec2 {
        // PLATFORM(ios): the home indicator stands below only.
        inset_size(size, margin, cfg!(target_os = "ios"))
    }
}

fn inset_size(size: Vec2, margin: Vec2, bottom_only: bool) -> Vec2 {
    let vertical = if bottom_only { margin.y } else { margin.y * 2. };
    size - Vec2::new(2. * margin.x, vertical)
}

/// Has every text written at the scale it is shown at.
///
/// Bevy measures a text again when its *node* has another scale than the
/// window. A text drawn in the frame the scale changes in can be told the old
/// one first and the new one a frame later, when its node has long been laid out
/// at the new one: nothing differs, and the text stays as it was written until
/// the next change (`measure_text_system`, bevy 0.20.1).
fn rewrite(
    mut texts: Query<
        (&mut Text, &ComputedUiRenderTargetInfo, &TextLayoutInfo),
        Changed<ComputedUiRenderTargetInfo>,
    >,
) {
    for (mut text, shown, written) in &mut texts {
        if (shown.scale_factor() - written.scale_factor).abs() > 1e-5 {
            text.set_changed();
        }
    }
}

/// Adds [`rewrite`] where Bevy has handed the scale down and has not measured
/// a text yet.
pub(crate) fn write_at_the_scale(app: &mut App) {
    use bevy::ui::UiSystems::{Content, Propagate};
    app.add_systems(PostUpdate, rewrite.after(Propagate).before(Content));
}

/// Applies the canvas fit, a phone's own in the shell, and, at a table, the
/// big-screen step. Writes only on change: changing this resource relays out every UI tree.
pub fn follow_the_window(
    phase: Option<Res<State<DuelPhase>>>,
    windows: Query<&Window>,
    mut ui: ResMut<UiScale>,
    edges: Option<Res<SafeEdges>>,
    input: Option<Res<InputClass>>,
) {
    let open = phase.is_some_and(|p| *p.get() != DuelPhase::Closed);
    let want = match windows.single() {
        Ok(window) => {
            let size = Vec2::new(window.width(), window.height());
            let margin = edges
                .as_deref()
                .copied()
                .unwrap_or_default()
                .margin(window, 1.);
            let usable = SafeEdges::content_size(size, margin);
            let platform = Platform::current();
            let input = input.as_deref().copied().unwrap_or_default();
            let fit = if open {
                fit_scale(usable, platform)
            } else {
                shell_scale(size, usable, platform, input)
            };
            fit * if open { table_scale(size / fit) } else { 1.0 }
        }
        _ => 1.0,
    };
    if (ui.0 - want).abs() > f32::EPSILON {
        ui.0 = want;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn landscape_home_indicator_leaves_the_top_edge_free() {
        let size = Vec2::new(852., 393.);
        let margin = Vec2::new(59., 21.);
        assert_eq!(inset_size(size, margin, true), Vec2::new(734., 372.));
        assert_eq!(inset_size(size, margin, false), Vec2::new(734., 351.));
        assert_eq!(inset_size(size, Vec2::ZERO, true), size);
    }

    #[test]
    fn cutouts_leave_the_lobby_centred_in_either_landscape_orientation() {
        let window = Window {
            resolution: bevy::window::WindowResolution::new(2404, 1080)
                .with_scale_factor_override(2.4375),
            ..default()
        };
        let scale = window.height() / 720.;
        let edges = SafeEdges::from_cutout(161, 0, 0, 0);
        assert_eq!(edges, SafeEdges::from_cutout(0, 0, 161, 0));
        let margin = edges.margin(&window, scale);
        let canvas = space(&window, Some(&UiScale(scale)));
        assert!((margin.x * scale * window.scale_factor() - 161.).abs() < 0.001);
        assert!((canvas.x - 2. * margin.x - 1388.).abs() < 0.001);
        assert_eq!(SafeEdges::default().margin(&window, scale), Vec2::ZERO);
        assert_eq!(SafeEdges::from_cutout(12, 8, 24, 3).0, UVec2::new(24, 8));
    }

    #[test]
    fn native_canvas_shrinks_uniformly_and_preserves_web_layout() {
        for (size, want) in [
            (Vec2::new(1280.0, 720.0), 1.0),
            (Vec2::new(960.0, 540.0), 0.75),
            (Vec2::new(960.0, 600.0), 0.75),
            (Vec2::new(800.0, 600.0), 0.625),
            (Vec2::new(1920.0, 540.0), 0.75),
            (Vec2::new(1920.0, 1080.0), 1.0),
            (Vec2::new(844., 390.), 390. / 720.),
        ] {
            let scale = fit_scale(size, Platform::Desktop);
            assert!((scale - want).abs() < 1e-6);
            let canvas = size / scale;
            assert!(canvas.x >= DESKTOP_MIN.x && canvas.y >= DESKTOP_MIN.y);
            assert!(((canvas.x / canvas.y) - size.x / size.y).abs() < 1e-6);
            assert!((fit_scale(size, Platform::Mobile) - want).abs() < 1e-6);
            assert!((fit_scale(size, Platform::Web) - 1.0).abs() < 1e-6);
        }
        for size in [Vec2::ZERO, Vec2::new(0.0, 720.0), Vec2::NAN] {
            assert!((fit_scale(size, Platform::Desktop) - 1.0).abs() < 1e-6);
        }
    }

    #[test]
    fn small_desktop_canvas_preserves_cursor_and_table_projection_at_both_dpis() {
        for dpi in [1.0, 2.0] {
            let mut window = Window {
                resolution: bevy::window::WindowResolution::new(960, 540)
                    .with_scale_factor_override(dpi),
                ..default()
            };
            window.resolution.set(960.0, 540.0);
            window.set_cursor_position(Some(Vec2::new(360.0, 202.5)));
            let ui = UiScale(0.75);
            assert!(space(&window, Some(&ui)).distance(DESKTOP_MIN) < 1e-3);
            assert!(
                cursor(&window, Some(&ui))
                    .unwrap()
                    .distance(Vec2::new(480.0, 270.0))
                    < 1e-3
            );
        }
        for (measured, projected) in shelves(Vec2::new(960.0, 540.0), 0.75) {
            assert!((measured.middle * 0.75).distance(projected.middle) < 0.5);
            assert!((measured.along * 0.75 - projected.along).abs() < 0.5);
        }
    }

    #[test]
    fn the_table_scale_is_one_up_to_1080p_and_steps_past_it() {
        for (w, h) in [(1280.0, 720.0), (1708.0, 1032.0), (1920.0, 1080.0)] {
            assert!(
                (table_scale(Vec2::new(w, h)) - 1.0).abs() < f32::EPSILON,
                "{w}x{h}"
            );
        }
        assert!((table_scale(Vec2::new(2560.0, 1440.0)) - 1.25).abs() < 1e-6);
        assert!((table_scale(Vec2::new(3840.0, 2160.0)) - 1.75).abs() < 1e-6);
    }

    /// The hand's cards keep their share of the window's height: 129 px of
    /// 1080 at 1080p, and 1.75 × that of 2160 at 4K (it was 129 of 2160).
    #[test]
    fn a_hand_card_keeps_its_share_of_a_big_window() {
        let share = |h: f32, w: f32| crate::hud::HAND_CARD_H * table_scale(Vec2::new(w, h)) / h;
        let at_1080 = share(1080.0, 1920.0);
        let at_2160 = share(2160.0, 3840.0);
        assert!(at_2160 > 0.85 * at_1080, "{at_2160} vs {at_1080}");
        assert!(share(1440.0, 2560.0) > 0.9 * at_1080);
    }

    /// Every seat's shelf, measured as the client does, in a window of this
    /// size under this UI scale, and the shelves projected straight onto the
    /// window (logical pixels) by the same rig.
    fn shelves(window: Vec2, ui: f32) -> Vec<(crate::hud::Shelf, crate::hud::Shelf)> {
        use crate::table::{CameraRig, Canvas, Lens, ShownRig, TableCamera, apply_camera_rig};
        use baylee_client_core::layout::TableLayout;
        use baylee_core::ids::PlayerId;

        let mut app = App::new();
        app.world_mut().spawn(Window {
            resolution: bevy::window::WindowResolution::new(window.x as u32, window.y as u32)
                .with_scale_factor_override(1.0),
            ..default()
        });
        // The canvas the camera frames in, as `frame_table` reads it.
        let canvas = Canvas::hud(window / ui);
        let seats: Vec<_> = (0..4).map(PlayerId::new).collect();
        let table = TableLayout::new(&seats, canvas.aspect(), None);
        let duel = crate::Duel {
            layout: Some(table.clone()),
            ..Default::default()
        };
        app.insert_resource(CameraRig::home(&table, canvas))
            .insert_resource(duel)
            .insert_resource(UiScale(ui))
            .init_resource::<ShownRig>()
            .init_resource::<crate::hud::Shelves>()
            .init_resource::<Time>()
            .init_resource::<crate::prefs::Prefs>()
            .add_systems(
                Update,
                (apply_camera_rig, crate::hud::measure_shelves).chain(),
            );
        app.world_mut().spawn((TableCamera, Transform::default()));
        app.update();
        let rig = app
            .world()
            .resource::<ShownRig>()
            .rig()
            .expect("the camera was applied");
        let lens = Lens::new(rig, window);
        let measured = app.world().resource::<crate::hud::Shelves>().0.clone();
        assert_eq!(
            measured.len(),
            table.on_felt().count(),
            "every seat measured"
        );
        table
            .on_felt()
            .map(|slot| {
                let ui_shelf = measured
                    .iter()
                    .find_map(|(p, s)| (*p == slot.player).then_some(*s))
                    .expect("the seat's shelf");
                let corners = lens.corners(slot.ledge_corners()).expect("in front");
                (ui_shelf, crate::hud::Shelf::of(corners, false))
            })
            .collect()
    }

    /// At 3840 × 2160 the HUD draws 1.75 times larger, and a seat's bar still
    /// stands on its seat: the shelf, measured in the UI's units and drawn at
    /// the scale, is where the rig projects the seat's ledge on the window.
    #[test]
    fn a_seat_bar_stays_on_its_seat_at_4k() {
        let window = Vec2::new(3840.0, 2160.0);
        let ui = table_scale(window);
        assert!((ui - 1.75).abs() < 1e-6);
        for (measured, projected) in shelves(window, ui) {
            let drawn = measured.middle * ui;
            assert!(
                drawn.distance(projected.middle) < 0.5,
                "drawn at {drawn}, the seat is at {}",
                projected.middle
            );
            assert!((measured.along * ui - projected.along).abs() < 0.5);
        }
    }

    /// Up to 1920 × 1080 nothing changes: the scale is 1 and the shelves are
    /// the window's own pixels.
    #[test]
    fn nothing_moves_at_1080p() {
        let window = Vec2::new(1920.0, 1080.0);
        let ui = table_scale(window);
        assert!((ui - 1.0).abs() < f32::EPSILON);
        for (measured, projected) in shelves(window, ui) {
            assert!(measured.middle.distance(projected.middle) < 1e-3);
        }
    }

    #[test]
    fn the_ui_scale_follows_the_table_and_returns_to_one_in_the_lobby() {
        let mut app = App::new();
        app.add_plugins(bevy::state::app::StatesPlugin)
            .init_state::<DuelPhase>()
            .init_resource::<UiScale>()
            .add_systems(Update, follow_the_window);
        app.world_mut().spawn(Window {
            resolution: bevy::window::WindowResolution::new(3840, 2160)
                .with_scale_factor_override(1.0),
            ..default()
        });
        app.update();
        assert!((app.world().resource::<UiScale>().0 - 1.0).abs() < 1e-6);
        app.world_mut()
            .resource_mut::<NextState<DuelPhase>>()
            .set(DuelPhase::Playing);
        app.update();
        app.update();
        assert!((app.world().resource::<UiScale>().0 - 1.75).abs() < 1e-6);
        app.world_mut()
            .resource_mut::<NextState<DuelPhase>>()
            .set(DuelPhase::Closed);
        app.update();
        app.update();
        assert!((app.world().resource::<UiScale>().0 - 1.0).abs() < 1e-6);
    }

    /// Draws what stands on `shelf` anew as the answer tray does it: a label
    /// into its button, the button into the row, the row onto the shelf.
    fn redraw(world: &mut World, shelf: Entity) {
        let mut commands = world.commands();
        let row = commands.spawn(Node::default()).id();
        let button = commands.spawn((Node::default(), Pickable::IGNORE)).id();
        let label = commands.spawn(Text::new("Pay")).id();
        commands.entity(button).add_child(label);
        commands.entity(row).add_child(button);
        commands
            .entity(shelf)
            .despawn_related::<Children>()
            .add_child(row);
        world.flush();
    }

    /// After a live resize the greyed-out Pay label and the trigger run's
    /// sheet were written in the size of the window before: they are drawn
    /// anew in the very frame the scale changes in.
    #[test]
    fn a_text_drawn_anew_as_the_window_changes_has_the_new_size() {
        use bevy::camera::{ComputedCameraValues, RenderTargetInfo};
        let (mut app, _) = crate::shellkit::header::testing::layout_app();
        write_at_the_scale(&mut app);
        let info = RenderTargetInfo {
            physical_size: UVec2::new(1280, 720),
            scale_factor: 1.0,
        };
        let camera = Camera {
            computed: ComputedCameraValues {
                target_info: Some(info),
                ..default()
            },
            ..default()
        };
        let world = app.world_mut();
        world.spawn((bevy::ui::IsDefaultUiCamera, camera, Camera2d));
        // Bevy hands the scale down in the order its tables came to be in, and
        // tells a label the old scale only if a row like its own stood before
        // the shelf did.
        let before = world.spawn(Node::default()).id();
        redraw(world, before);
        app.update();
        let shelf = app
            .world_mut()
            .spawn((Node::default(), Name::new("a table of its own")))
            .id();
        redraw(app.world_mut(), shelf);
        app.update();
        app.update();
        for scale in [0.6, 1.4, 1.0] {
            app.world_mut().resource_mut::<UiScale>().0 = scale;
            redraw(app.world_mut(), shelf);
            app.update();
            app.update();
            let world = app.world_mut();
            let mut texts = world.query::<&TextLayoutInfo>();
            let written: Vec<_> = texts.iter(world).map(|text| text.scale_factor).collect();
            assert_eq!(written, [scale; 2]);
        }
    }
}
