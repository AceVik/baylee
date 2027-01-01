//! Recording has one owner. Only a physical press in an eligible conversation
//! creates it. Closing its sheet cancels it, even during a permission prompt.
use super::{ChatUi, Files, P, Page, Sheet, SocialHost, Transfer, destination};
use baylee_client_core::social::media::voice as codec;
use bevy::{input::touch::Touch, prelude::*, ui::Pressed};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
};
use std::time::Instant;

mod playback;
mod view;
pub(super) use playback::Player;
pub(in crate::social) use view::icon;
pub(super) use view::{Locator, row, sheet};

// PLATFORM-TODO(browser, ios): no microphone until the page and iOS can ask for capture.
#[cfg_attr(
    any(target_arch = "wasm32", target_os = "ios"),
    path = "voice/unsupported.rs"
)]
mod device;

pub(in crate::social) const AVAILABLE: bool = device::AVAILABLE;

#[derive(Component)]
#[require(crate::ui_button::Reachable)]
pub(in crate::social) struct Mic;

#[derive(Component)]
pub(in crate::social) struct Indicator;

struct Meter {
    ms: u32,
    levels: Vec<u8>,
}
struct Review {
    samples: Vec<i16>,
    levels: Vec<u8>,
}

struct Capture {
    granted: AtomicBool,
    foreground: AtomicBool,
    view: Mutex<Meter>,
    stop: AtomicBool,
    failed: AtomicBool,
    result: Mutex<Option<Result<Review, ()>>>,
}
impl Capture {
    // Permission prompts can take focus. Wait for a foreground frame after
    // the answer before touching the device, including on an immediate grant.
    fn permitted(&self) -> Option<()> {
        crate::activity::microphone(|| self.stopped())?;
        self.granted.store(true, Ordering::Release);
        for _ in 0..200 {
            if self.stopped() {
                return None;
            }
            if self.foreground.load(Ordering::Acquire) {
                return Some(());
            }
            std::thread::park_timeout(std::time::Duration::from_millis(50));
        }
        None
    }

    fn stopped(&self) -> bool {
        self.stop.load(Ordering::Acquire)
    }
    fn fail(&self) {
        self.failed.store(true, Ordering::Release);
        self.stop.store(true, Ordering::Release);
    }
}

pub(super) struct Recording {
    capture: Arc<Capture>,
    worker: Option<std::thread::Thread>,
    since: Instant,
    down: bool,
    at: Option<Vec2>,
}
impl Drop for Recording {
    fn drop(&mut self) {
        self.stop();
    }
}
impl Recording {
    pub fn stop(&self) {
        self.capture.stop.store(true, Ordering::Release);
        if let Some(thread) = &self.worker {
            thread.unpark();
        }
    }

    fn new(at: Option<Vec2>) -> Self {
        Self {
            capture: Arc::new(Capture {
                granted: AtomicBool::new(false),
                foreground: AtomicBool::new(false),
                view: Mutex::new(Meter {
                    ms: 0,
                    levels: vec![0; codec::BARS],
                }),
                stop: AtomicBool::new(false),
                failed: AtomicBool::new(false),
                result: Mutex::new(None),
            }),
            worker: None,
            since: Instant::now(),
            down: true,
            at,
        }
    }

    fn start(at: Option<Vec2>) -> Option<Self> {
        if cfg!(test) || !AVAILABLE {
            return None;
        }
        let mut current = Self::new(at);
        let control = current.capture.clone();
        let thread = std::thread::Builder::new()
            .name("voice input".into())
            .spawn(move || {
                let samples = control.permitted().and_then(|()| device::record(&control));
                if let Ok(mut result) = control.result.lock() {
                    *result = Some(
                        samples
                            .map(|samples| Review {
                                levels: codec::peaks(&samples),
                                samples,
                            })
                            .ok_or(()),
                    );
                }
            })
            .ok()?;
        current.worker = Some(thread.thread().clone());
        Some(current)
    }

    #[cfg(feature = "dev-control")]
    pub(super) fn synthetic() -> Self {
        let mut recording = Self::new(None);
        recording.down = false;
        recording
    }
}

impl Files {
    fn hear_input(&mut self, down: bool, at: Option<Vec2>, ui: &mut ChatUi) {
        let Some(recording) = &mut self.page.recording else {
            return;
        };
        if recording.worker.is_none() {
            return;
        }
        if recording.down {
            if at
                .zip(recording.at)
                .is_some_and(|(p, start)| p.distance(start) > 65.)
            {
                self.close(ui);
                return;
            }
            if !down {
                recording.down = false;
                if recording.since.elapsed().as_millis() >= 320 {
                    recording.stop();
                }
            }
        }
        let answer = recording
            .capture
            .result
            .lock()
            .ok()
            .and_then(|mut slot| slot.take());
        if let Some(samples) = answer {
            self.page.recording = None;
            if let Ok(Review { samples, levels }) = samples {
                self.page.time_ms = u32::try_from(samples.len())
                    .unwrap_or_default()
                    .div_ceil(24);
                self.page.levels = levels;
                self.page.samples = Some(Arc::new(samples));
                self.page.transfer = Transfer::Prepared;
            } else {
                self.page.refused = true;
            }
            self.bump();
        } else if let Ok(view) = recording.capture.view.lock()
            && view.ms / 100 != self.page.time_ms / 100
        {
            self.page.time_ms = view.ms;
            self.page.levels.clone_from(&view.levels);
        }
    }
}

#[allow(clippy::too_many_arguments)] // The button, the holding pointer and the foreground window.
fn record(
    mut lifecycle: MessageReader<bevy::window::AppLifecycle>,
    pressed: Query<(), (With<Mic>, Added<Pressed>)>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    mouse: Option<Res<ButtonInput<MouseButton>>>,
    touches: Option<Res<Touches>>,
    mut host: ResMut<SocialHost>,
    mut ui: ResMut<ChatUi>,
    mut dots: Query<&mut Node, With<Indicator>>,
) {
    let host = host.bypass_change_detection();
    let window = windows.iter().next();
    let active = lifecycle
        .read()
        .all(|e| *e == bevy::window::AppLifecycle::Running);
    let focused = active && window.is_some_and(|w| w.focused);
    let touch = touches.as_ref().and_then(|t| t.iter().next());
    let down = mouse.is_some_and(|m| m.pressed(MouseButton::Left)) || touch.is_some();
    let point = touch
        .map(Touch::position)
        .or_else(|| {
            touches
                .as_ref()
                .and_then(|t| t.iter_just_released().next())
                .map(Touch::position)
        })
        .or_else(|| window.and_then(Window::cursor_position));
    if let Some(recording) = &host.files.page.recording {
        let control = &recording.capture;
        if focused
            && control.granted.load(Ordering::Acquire)
            && !control.foreground.swap(true, Ordering::AcqRel)
            && let Some(worker) = &recording.worker
        {
            worker.unpark();
        }
        let capturing = control.foreground.load(Ordering::Acquire);
        if recording.worker.is_some()
            && ((!focused && capturing)
                || !ui.shown()
                || ui.sheet != Some(Sheet::Media)
                || !ui.media_ready
                || (capturing && touches.is_some_and(|t| t.iter_just_canceled().next().is_some())))
        {
            host.files.close(&mut ui);
        } else if focused {
            host.files.hear_input(down, point, &mut ui);
        } else if let Some(recording) = host.files.page.recording.as_mut() {
            recording.down = false;
        }
    } else if !pressed.is_empty()
        && focused
        && ui.shown()
        && ui.sheet.is_none()
        && ui.media_ready
        && host.files.ready
        && host.files.task.is_none()
        && host
            .central
            .as_ref()
            .is_some_and(|b| b.handle.is_active() && b.trouble().is_none())
        && let Some(m) = host.machine()
        && m.composer().text().is_empty()
        && let Some(target) = destination(m)
    {
        host.files.voice.stop();
        let recording = Recording::start(point);
        host.files.page = Page {
            target: Some(target),
            refused: recording.is_none(),
            recording,
            levels: vec![0; codec::BARS],
            ..default()
        };
        ui.sheet = Some(Sheet::Media);
        ui.typing = false;
        host.files.bump();
    }
    let display = if host.files.page.recording.is_some() {
        Display::Flex
    } else {
        Display::None
    };
    for mut node in &mut dots {
        if node.display != display {
            node.display = display;
        }
    }
}

pub(super) fn install(app: &mut App) {
    playback::install(app);
    app.add_systems(
        Update,
        view::live.run_if(resource_exists::<crate::social::zoom::Zoom>),
    );
    app.add_message::<bevy::window::AppLifecycle>()
        .add_systems(Update, record);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stand_in(held_ms: u64) -> (Files, Arc<Capture>) {
        let mut files = Files::default();
        let mut recording = Recording::new(Some(Vec2::ZERO));
        recording.since -= std::time::Duration::from_millis(held_ms);
        recording.worker = Some(std::thread::current());
        let capture = recording.capture.clone();
        files.page.recording = Some(recording);
        (files, capture)
    }

    #[test]
    fn a_tap_continues_a_hold_stops_and_sliding_away_discards() {
        let mut ui = ChatUi::default();
        let (mut tap, a) = stand_in(0);
        tap.hear_input(false, None, &mut ui);
        assert!(!a.stopped());
        tap.stop();
        assert!(a.stopped());
        let (mut hold, b) = stand_in(600);
        hold.hear_input(false, None, &mut ui);
        assert!(b.stopped());
        let (mut slide, c) = stand_in(0);
        slide.hear_input(true, Some(Vec2::new(120., 0.)), &mut ui);
        assert!(c.stopped());
        assert!(!slide.recording());
        assert!(slide.page.samples.is_none());
    }

    #[test]
    fn a_finished_input_goes_to_review_and_a_refusal_never_restarts() {
        let mut ui = ChatUi::default();
        for accepted in [false, true] {
            let (mut files, control) = stand_in(600);
            *control.result.lock().unwrap() = Some(if accepted {
                Ok(Review {
                    samples: vec![0; 240],
                    levels: vec![0; 48],
                })
            } else {
                Err(())
            });
            files.hear_input(false, None, &mut ui);
            assert!(!files.recording());
            assert_eq!(files.page.refused, !accepted);
            assert_eq!(files.page.samples.is_some(), accepted);
            assert!(files.task.is_none());
        }
    }
}
