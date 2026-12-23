//! The soundtrack in a browser: the same recordings, fetched beside the page
//! as they are needed and decoded by the browser as they play.
//!
// PLATFORM(browser): a native client holds the files and mixes them on a
// thread of its own. A page has one thread, on which every long frame would be
// a gap in the music, and the browser has a player that streams. What sounds
// when, and how loud, is the native mixer's too (`client-core::music::desk`).

use baylee_client_core::music::desk::{Desk, Playing, Progress, VOICES, knee};
use baylee_client_core::music::{ScoreRequest, Track};
use bevy::platform::time::Instant;
use bevy::prelude::*;
use send_wrapper::SendWrapper;
use std::{cell::Cell, rc::Rc, time::Duration};
use wasm_bindgen::{JsCast as _, JsValue, closure::Closure};
use web_sys::{AudioContext, AudioContextState, GainNode, HtmlAudioElement, HtmlMediaElement};

use super::{Gain, Heard, SILENT_GAIN, set_loading};
use crate::settings::ClientSettings;

/// How fast a gain follows its value, in seconds: well above a frame, far
/// below a fade.
const GLIDE: f64 = 0.02;
/// How long a player that did not start is left alone.
const AGAIN: Duration = Duration::from_secs(5);
/// The knee takes −1 to 1 and the voices' sum may pass that, so they go
/// through it at half their level.
const HEADROOM: f32 = 2.0;

/// One voice: the browser's player for a file, and its gain.
struct Voice {
    player: HtmlAudioElement,
    gain: GainNode,
    start: Option<u32>,
    asked: Option<Instant>,
}

pub(super) struct Players {
    context: AudioContext,
    volume: GainNode,
    voices: [Voice; VOICES],
    desk: Desk,
    /// Whether a tab nobody looks at is to be silent.
    quiet_unseen: Rc<Cell<bool>>,
}

/// The page's players; none before music is first to be heard.
#[derive(Default)]
pub(super) enum Page {
    #[default]
    Unasked,
    Plays(SendWrapper<Players>),
    /// This browser would not make them.
    Refused,
}

/// Plays what the conductor asks for, at the amplitude the settings leave.
pub(super) fn perform(
    time: Res<Time<Real>>,
    heard: Res<Heard>,
    gain: Res<Gain>,
    settings: Option<Res<ClientSettings>>,
    mut page: Local<Page>,
) {
    if gain.0 <= SILENT_GAIN {
        if let Page::Plays(players) = &*page {
            players.rest();
        }
        return;
    }
    if matches!(*page, Page::Unasked) {
        *page = match Players::new() {
            Ok(players) => Page::Plays(SendWrapper::new(players)),
            Err(error) => {
                warn!(?error, "this browser plays no music");
                set_loading(false);
                Page::Refused
            }
        };
    }
    if let Page::Plays(players) = &mut *page {
        players
            .quiet_unseen
            .set(settings.is_some_and(|s| s.audio.mute_in_background));
        players.play(heard.0, gain.0, time.delta_secs());
    }
}

impl Players {
    fn new() -> Result<Self, JsValue> {
        // `web/boot.js` lets every context of the page sound from the player's
        // first press on.
        let context = AudioContext::new()?;
        let volume = context.create_gain()?;
        volume.gain().set_value(0.0);
        volume.connect_with_audio_node(&context.destination())?;
        let bend = context.create_wave_shaper()?;
        #[allow(clippy::cast_precision_loss)] // 1024 steps
        let mut curve: Vec<f32> = (0..=1024)
            .map(|i| knee(HEADROOM * (i as f32 / 512.0 - 1.0)))
            .collect();
        bend.set_curve_opt_f32_slice(Some(&mut curve));
        bend.connect_with_audio_node(&volume)?;
        let voice = || -> Result<Voice, JsValue> {
            let player = HtmlAudioElement::new()?;
            player.set_preload("auto");
            let gain = context.create_gain()?;
            gain.gain().set_value(0.0);
            context
                .create_media_element_source(&player)?
                .connect_with_audio_node(&gain)?;
            gain.connect_with_audio_node(&bend)?;
            Ok(Voice {
                player,
                gain,
                start: None,
                asked: None,
            })
        };
        let voices = [voice()?, voice()?, voice()?];
        let quiet_unseen = Rc::new(Cell::new(false));
        fall_silent_unseen(volume.clone(), context.clone(), quiet_unseen.clone())?;
        Ok(Self {
            context,
            volume,
            voices,
            desk: Desk::default(),
            quiet_unseen,
        })
    }

    fn play(&mut self, request: ScoreRequest, gain: f32, dt: f32) {
        // Before the first press a browser lets no page sound at all, and what
        // cannot be heard is not fetched.
        if self.context.state() != AudioContextState::Running {
            set_loading(false);
            return;
        }
        let now = self.context.current_time();
        glide(&self.volume, gain, now);
        let progress = self.voices.each_ref().map(Voice::progress);
        self.desk.advance(request, dt, progress);
        let mut coming = false;
        for (i, voice) in self.voices.iter_mut().enumerate() {
            let wanted = self.desk.voice(i);
            voice.follow(wanted);
            coming |= wanted.is_some() && voice.progress() == Progress::Coming;
            glide(
                &voice.gain,
                wanted.map_or(0.0, |wanted| wanted.amplitude / HEADROOM),
                now,
            );
        }
        set_loading(coming);
    }

    /// Nobody hears it: nothing is fetched or decoded, and each voice stays
    /// where it is.
    fn rest(&self) {
        for voice in &self.voices {
            if !voice.player.paused() {
                let _ = voice.player.pause();
            }
        }
    }
}

fn glide(node: &GainNode, value: f32, now: f64) {
    let _ = node.gain().set_target_at_time(value, now, GLIDE);
}

/// A hidden tab draws no frames, so nothing would tell the music that the
/// player went away. The next frame after they are back raises it again.
fn fall_silent_unseen(
    volume: GainNode,
    context: AudioContext,
    wanted: Rc<Cell<bool>>,
) -> Result<(), JsValue> {
    let Some(document) = web_sys::window().and_then(|window| window.document()) else {
        return Ok(());
    };
    let page = document.clone();
    let heard = Closure::<dyn FnMut()>::new(move || {
        if page.hidden() && wanted.get() {
            glide(&volume, 0.0, context.current_time());
        }
    });
    document
        .add_event_listener_with_callback("visibilitychange", heard.as_ref().unchecked_ref())?;
    // It listens for as long as the page is open.
    heard.forget();
    Ok(())
}

impl Voice {
    fn progress(&self) -> Progress {
        if self.start.is_none() || self.player.ready_state() < HtmlMediaElement::HAVE_FUTURE_DATA {
            return if self.player.ended() {
                Progress::Over
            } else {
                Progress::Coming
            };
        }
        if self.player.ended() {
            return Progress::Over;
        }
        #[allow(clippy::cast_possible_truncation)] // minutes
        let left = (self.player.duration() - self.player.current_time()) as f32;
        Progress::Left(if left.is_nan() { f32::INFINITY } else { left })
    }

    fn follow(&mut self, wanted: Option<Playing>) {
        let Some(wanted) = wanted else {
            if self.start.take().is_some() {
                let _ = self.player.pause();
                // The browser gives the file's bytes back with its address.
                let _ = self.player.remove_attribute("src");
                self.player.load();
            }
            return;
        };
        if self.start != Some(wanted.start) {
            self.start = Some(wanted.start);
            self.asked = None;
            self.player.set_src(&url(wanted.track));
            // While the tab is hidden nothing hands the loop over to its own
            // head: the browser then starts it again by itself.
            self.player.set_loop(wanted.track.overlap().is_some());
        }
        let due = self.asked.is_none_or(|asked| asked.elapsed() >= AGAIN);
        if !due || !self.player.paused() || self.player.ended() {
            return;
        }
        self.asked = Some(Instant::now());
        if self.player.error().is_some() {
            // It did not come: ask for the file again.
            self.player.load();
        }
        if let Ok(playing) = self.player.play() {
            // A refusal is answered by asking again, not in the console.
            wasm_bindgen_futures::spawn_local(async move {
                let _ = wasm_bindgen_futures::JsFuture::from(playing).await;
            });
        }
    }
}

/// Where `cargo dev web-staging` lays a recording.
fn url(track: Track) -> String {
    let name = track.file().rsplit('/').next().unwrap_or_default();
    format!("assets/music/{name}")
}
