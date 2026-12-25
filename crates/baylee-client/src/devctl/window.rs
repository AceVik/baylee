//! Keep harness coordinates inside the client and choose its test display.

use bevy::app::MainScheduleOrder;
use bevy::ecs::schedule::ScheduleLabel;
use bevy::prelude::*;
use bevy::window::{MonitorSelection, PrimaryWindow};
use bevy::winit::WinitMonitors;

use super::DevControl;

#[derive(ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
struct RestorePointer;

#[derive(ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
struct HidePointer;

pub(super) fn install(app: &mut App) {
    app.add_systems(RestorePointer, restore_pointer)
        .add_systems(HidePointer, hide_pointer);
    if super::passive() {
        app.add_systems(Update, (lift_while_capturing, release_held_shots).chain());
    }
    let mut order = app.world_mut().resource_mut::<MainScheduleOrder>();
    order.insert_before(PreUpdate, RestorePointer);
    order.insert_before(Last, HidePointer);
}

/// How long a passive window stays above the others after its last capture:
/// a check takes its screenshots a few at a time, and a window that went
/// down between them would have to come up and be drawn afresh for each.
const LIFT_LINGER: std::time::Duration = std::time::Duration::from_secs(1);

/// Whether the window is lifted now, and when a capture was last seen.
fn lifted(
    capturing: bool,
    last: Option<std::time::Duration>,
    now: std::time::Duration,
) -> (bool, Option<std::time::Duration>) {
    let last = if capturing { Some(now) } else { last };
    let lift = last.is_some_and(|at| now.saturating_sub(at) < LIFT_LINGER);
    (lift, last)
}

/// A passive macOS window can be fully covered before the first capture.
/// Metal then has no drawable, while the harness waits for the login reveal
/// before requesting a screenshot. Allow time for normal window mapping,
/// then keep a necessary lift through submission and splash dismissal.
#[cfg(target_os = "macos")]
#[derive(Default)]
struct StartupLift {
    mapped: Option<std::time::Duration>,
    active: bool,
}

#[cfg(target_os = "macos")]
impl StartupLift {
    fn needed(&mut self, now: std::time::Duration, waiting: bool) -> bool {
        let since = *self.mapped.get_or_insert(now);
        self.active |= waiting && now.saturating_sub(since) >= SETTLE;
        self.active
    }
}

/// Lifts a passive window for captures and, on macOS, a blocked first
/// presentation. It no longer stays on top
/// for the whole run (owner, 29.10.2026), but wgpu acquires no drawable for a
/// window macOS reports occluded, so a covered window would capture nothing
/// but black: while a screenshot is pending or a recording takes frames, it
/// stands above the others, still without the focus and still letting the
/// pointer through. A screenshot asked while it stands at the normal level
/// waits in `DevControl::held_shots` until it has stood above them a moment
/// (`release_held_shots`). It also stands there while its pointer is drawn:
/// then somebody watches (`hand.rs`).
fn lift_while_capturing(
    shots: Query<(), With<bevy::render::view::screenshot::Screenshot>>,
    control: Res<DevControl>,
    (recorder, hand): (
        Option<Res<super::recording::Recorder>>,
        Res<super::hand::Hand>,
    ),
    time: Res<Time<Real>>,
    mut last: Local<Option<std::time::Duration>>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
    #[cfg(target_os = "macos")] (paint, mut startup): (
        Option<Res<crate::standalone::opening::FirstPaint>>,
        Local<StartupLift>,
    ),
) {
    let capturing = !shots.is_empty()
        || !control.held_shots.is_empty()
        || recorder.is_some_and(|recorder| recorder.capturing())
        || hand.watched();
    let (lift, seen) = lifted(capturing, *last, time.elapsed());
    *last = seen;
    let Ok(mut window) = windows.single_mut() else {
        return;
    };
    #[cfg(target_os = "macos")]
    let lift = lift
        || (window.visible
            && paint
                .is_some_and(|paint| startup.needed(time.elapsed(), paint.waiting_for_drawable())));
    let level = if lift {
        bevy::window::WindowLevel::AlwaysOnTop
    } else {
        bevy::window::WindowLevel::Normal
    };
    if window.window_level != level {
        window.window_level = level;
    }
}

/// How long a held screenshot waits once its window stands above the others:
/// some frames, because the level is applied by winit at the end of one, and
/// some time, because the window server reports the window uncovered later.
/// Live QA 09.12.2026 on the owner's laptop, a full-screen window over it:
/// every first `/screenshot` after the lift came back black (also through
/// the Dev MCP's `dev_screenshot`), and a second one taken at once, with the
/// window still up, drew the table.
const SETTLE_FRAMES: u32 = 3;
const SETTLE: std::time::Duration = std::time::Duration::from_millis(250);

/// Whether a screenshot asked now has to wait for the window to come up:
/// a passive window at the normal level may be covered.
pub(super) fn lift_first(window: &Window) -> bool {
    super::passive() && window.window_level != bevy::window::WindowLevel::AlwaysOnTop
}

/// Whether a lift first seen at `since`, `frames` frames ago, has settled by
/// `now`.
fn settled(frames: u32, since: std::time::Duration, now: std::time::Duration) -> bool {
    frames >= SETTLE_FRAMES && now.saturating_sub(since) >= SETTLE
}

/// Hands the held screenshots to the renderer once the window has stood
/// above the others for [`SETTLE_FRAMES`] and [`SETTLE`]. Runs after
/// [`lift_while_capturing`], which lifts it for them.
fn release_held_shots(
    mut commands: Commands,
    mut control: ResMut<DevControl>,
    time: Res<Time<Real>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut up_since: Local<Option<(std::time::Duration, u32)>>,
) {
    let up = windows
        .single()
        .is_ok_and(|window| window.window_level == bevy::window::WindowLevel::AlwaysOnTop);
    if control.held_shots.is_empty() || !up {
        *up_since = None;
        return;
    }
    let now = time.elapsed();
    let (since, frames) = up_since.get_or_insert((now, 0));
    *frames += 1;
    if settled(*frames, *since, now) {
        *up_since = None;
        for job in control.held_shots.drain(..) {
            super::queue_screenshot(&mut commands, job);
        }
    }
}

fn restore_pointer(control: Res<DevControl>, mut windows: Query<&mut Window, With<PrimaryWindow>>) {
    if let Some(at) = control.virtual_cursor
        && let Ok(mut window) = windows.single_mut()
    {
        window
            .bypass_change_detection()
            .set_cursor_position(Some(at));
    }
}

fn hide_pointer(control: Res<DevControl>, mut windows: Query<&mut Window, With<PrimaryWindow>>) {
    if control.virtual_cursor.is_some()
        && let Ok(mut window) = windows.single_mut()
    {
        // winit's Last/changed_windows warps for Some(position), even if a
        // different Window field triggered change detection. None never warps.
        // All client input/layout systems have already run; next frame restores
        // the virtual position before picking and hit testing consume it.
        window.bypass_change_detection().set_cursor_position(None);
    }
}

pub(crate) fn monitor_selection() -> Result<Option<MonitorSelection>, String> {
    std::env::var("BAYLEE_DEV_MONITOR")
        .ok()
        .map(|value| parse_monitor(&value))
        .transpose()
}

fn parse_monitor(value: &str) -> Result<MonitorSelection, String> {
    if value == "primary" {
        return Ok(MonitorSelection::Primary);
    }
    value
        .parse::<usize>()
        .map(MonitorSelection::Index)
        .map_err(|_| {
            "BAYLEE_DEV_MONITOR must be 'primary' or a zero-based /monitors index".to_string()
        })
}

pub(crate) fn window_pos() -> Option<IVec2> {
    let raw = std::env::var("BAYLEE_DEV_WINDOW_POS").ok()?;
    let (x, y) = raw.split_once(',').or_else(|| raw.split_once('x'))?;
    let x = x.trim().parse::<i32>().ok()?;
    let y = y.trim().parse::<i32>().ok()?;
    ((-32768..=32767).contains(&x) && (-32768..=32767).contains(&y)).then_some(IVec2::new(x, y))
}

pub(crate) fn configure_monitor(
    monitors: Res<WinitMonitors>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
    mut exit: MessageWriter<AppExit>,
) {
    if let Some(at) = window_pos() {
        if let Ok(mut window) = windows.single_mut() {
            window.position = bevy::window::WindowPosition::At(at);
            window.set_maximized(false);
        }
        return;
    }
    let Ok(Some(selection)) = monitor_selection() else {
        return;
    };
    if let MonitorSelection::Index(index) = selection
        && monitors.nth(index).is_none()
    {
        // The standalone window is still hidden during Startup. Do not show
        // a fallback window on whichever display the owner is working on.
        baylee_client_core::say_err!(
            "BAYLEE_DEV_MONITOR index {index} is unavailable; closing the test client"
        );
        exit.write(AppExit::error());
        return;
    }
    if let Ok(mut window) = windows.single_mut() {
        // The native monitor inventory was empty during initial window creation.
        // Position while hidden and unmaximized; winit applies the position
        // before the maximize request in Last, on the selected display.
        window.position = bevy::window::WindowPosition::Centered(selection);
        window.set_maximized(super::window_size().is_none());
    }
}

pub(super) fn native_pointer(
    control: &mut DevControl,
    buttons: &ButtonInput<MouseButton>,
    windows: &mut Query<(Entity, &mut Window), With<PrimaryWindow>>,
) -> String {
    if !control.clicking.is_empty() || buttons.get_pressed().next().is_some() {
        return "{\"error\":\"finish pointer requests and release buttons first\"}".to_string();
    }
    control.virtual_cursor = None;
    if let Ok((_, mut window)) = windows.single_mut() {
        window.bypass_change_detection().set_cursor_position(None);
    }
    "{\"ok\":true,\"native\":true}".to_string()
}

pub(super) fn monitors_json(monitors: Option<&WinitMonitors>) -> String {
    let Some(monitors) = monitors else {
        return serde_json::json!({"error": "native monitor inventory unavailable"}).to_string();
    };
    let mut rows = Vec::new();
    // Use the same ordering as WindowPosition::Centered(MonitorSelection::Index).
    // ECS entity query order is not a monitor index.
    while let Some(monitor) = monitors.nth(rows.len()) {
        let position = monitor.position();
        let size = monitor.size();
        rows.push(serde_json::json!({
            "index": rows.len(), "name": monitor.name(),
            "x": position.x, "y": position.y,
            "width": size.width, "height": size.height,
            "scale": monitor.scale_factor(),
        }));
    }
    serde_json::json!({"monitors": rows}).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(target_os = "macos")]
    #[test]
    fn only_a_stalled_surface_needs_a_startup_lift() {
        let mut normal = StartupLift::default();
        let mut covered = StartupLift::default();
        let mapped = std::time::Duration::from_secs(3);
        assert!(!normal.needed(mapped, true));
        assert!(!normal.needed(mapped + SETTLE, false));
        assert!(!covered.needed(mapped, true));
        assert!(covered.needed(mapped + SETTLE, true));
        // Acquiring one drawable is not enough while pipelines are compiling.
        assert!(covered.needed(mapped + SETTLE + LIFT_LINGER, false));
    }

    #[test]
    fn a_window_is_lifted_while_capturing_and_sinks_a_moment_after() {
        let at = std::time::Duration::from_secs;
        let ms = std::time::Duration::from_millis;
        // Never captured: it stays where the owner's windows put it.
        assert_eq!(lifted(false, None, at(5)), (false, None));
        // A capture lifts it at once.
        assert_eq!(lifted(true, None, at(5)), (true, Some(at(5))));
        // It lingers a moment for the next screenshot of a run...
        assert_eq!(
            lifted(false, Some(at(5)), at(5) + ms(900)),
            (true, Some(at(5)))
        );
        // ...and then sinks back behind the owner's windows.
        assert_eq!(
            lifted(false, Some(at(5)), at(5) + LIFT_LINGER),
            (false, Some(at(5)))
        );
    }

    /// The system, not just the rule: a pending screenshot lifts the window
    /// in the frame it is asked for, and an empty queue leaves a fresh window
    /// at the normal level.
    #[test]
    fn a_pending_screenshot_lifts_the_window_and_nothing_else_does() {
        let (mut app, _tx) = super::super::tests::harness();
        app.init_resource::<Time<Real>>()
            .add_systems(Update, lift_while_capturing);
        let level = |app: &mut App| {
            let mut windows = app
                .world_mut()
                .query_filtered::<&Window, With<PrimaryWindow>>();
            windows.single(app.world()).unwrap().window_level
        };
        app.update();
        assert_eq!(level(&mut app), bevy::window::WindowLevel::Normal);
        app.world_mut()
            .spawn(bevy::render::view::screenshot::Screenshot::primary_window());
        app.update();
        assert_eq!(level(&mut app), bevy::window::WindowLevel::AlwaysOnTop);
    }

    #[test]
    fn a_held_screenshot_waits_for_frames_and_time_after_the_lift() {
        let ms = std::time::Duration::from_millis;
        let since = ms(10_000);
        assert!(!settled(1, since, since), "not on the frame of the lift");
        assert!(
            !settled(SETTLE_FRAMES, since, since + ms(16 * 3)),
            "three quick frames are not yet the window server's"
        );
        assert!(
            !settled(SETTLE_FRAMES - 1, since, since + SETTLE),
            "nor time alone: the level is applied at the end of a frame"
        );
        assert!(settled(SETTLE_FRAMES, since, since + SETTLE));
    }

    /// A held screenshot lifts the window in the frame it is asked for and
    /// is not handed to the renderer in that frame, so its picture is never
    /// the one drawn while the window was still covered.
    #[test]
    fn a_held_screenshot_lifts_the_window_before_it_is_taken() {
        let (mut app, _tx) = super::super::tests::harness();
        app.init_resource::<Time<Real>>()
            .add_systems(Update, (lift_while_capturing, release_held_shots).chain());
        let (reply, answered) = std::sync::mpsc::channel();
        app.world_mut()
            .resource_mut::<DevControl>()
            .held_shots
            .push(super::super::Job {
                path: "/screenshot".to_owned(),
                body: r#"{"path":"/tmp/never-written.png"}"#.to_owned(),
                reply,
            });
        app.update();
        let mut windows = app
            .world_mut()
            .query_filtered::<&Window, With<PrimaryWindow>>();
        assert_eq!(
            windows.single(app.world()).unwrap().window_level,
            bevy::window::WindowLevel::AlwaysOnTop,
            "the held shot did not lift the window"
        );
        let mut shots = app
            .world_mut()
            .query::<&bevy::render::view::screenshot::Screenshot>();
        assert_eq!(
            shots.iter(app.world()).count(),
            0,
            "the shot was taken in the frame of the lift"
        );
        assert_eq!(app.world().resource::<DevControl>().held_shots.len(), 1);
        assert!(answered.try_recv().is_err(), "answered before it was taken");
    }

    #[test]
    fn monitor_selection_is_explicit() {
        assert_eq!(parse_monitor("primary").unwrap(), MonitorSelection::Primary);
        assert_eq!(parse_monitor("2").unwrap(), MonitorSelection::Index(2));
        for bad in ["", "-1", "1.5", "display2", "999999999999999999999999"] {
            assert!(parse_monitor(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn virtual_pointer_is_hidden_even_when_another_window_field_changes() {
        let (mut app, tx) = super::super::tests::harness();
        app.add_systems(RestorePointer, restore_pointer)
            .add_systems(HidePointer, hide_pointer);
        let mut order = app.world_mut().resource_mut::<MainScheduleOrder>();
        order.insert_before(PreUpdate, RestorePointer);
        order.insert_before(Last, HidePointer);
        let _reply = super::super::tests::ask(&tx, "/pointer", r#"{"x":37,"y":52}"#);
        app.update();
        for _ in 0..4 {
            app.world_mut().run_schedule(RestorePointer);
            let mut windows = app
                .world_mut()
                .query_filtered::<&mut Window, With<PrimaryWindow>>();
            let mut window = windows.single_mut(app.world_mut()).unwrap();
            assert_eq!(window.cursor_position(), Some(Vec2::new(37.0, 52.0)));
            window.resolution.set(900.0, 700.0);
            app.update();
            let window = windows.single(app.world()).unwrap();
            assert_eq!(window.physical_cursor_position(), None);
        }
        let reply = super::super::tests::ask(&tx, "/pointer/native", "{}");
        app.update();
        assert!(reply.recv().unwrap().contains("\"native\":true"));
        assert!(
            app.world()
                .resource::<DevControl>()
                .virtual_cursor
                .is_none()
        );
        let mut windows = app
            .world_mut()
            .query_filtered::<&mut Window, With<PrimaryWindow>>();
        windows
            .single_mut(app.world_mut())
            .unwrap()
            .set_cursor_position(Some(Vec2::new(9.0, 8.0)));
        app.update();
        assert_eq!(
            windows.single(app.world()).unwrap().cursor_position(),
            Some(Vec2::new(9.0, 8.0))
        );
    }
}
