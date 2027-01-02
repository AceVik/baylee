//! Videos: one that is watched with its sound, and one that is about to go
//! out.
//!
//! | What | Where |
//! | --- | --- |
//! | Pictures, sound and the time they share | this file |
//! | The sound on its way out | `video/sound.rs` |
//! | A picture on the glass | `video/screen.rs` |
//! | The bar under a video that is watched | `video/bar.rs` |
//! | The part that goes out, pulled on a strip | `video/part.rs` |
//!
//! Nothing of a video file is read in the client's own process
//! (`baylee_video::apart`).
pub(super) mod bar;
pub(super) mod part;
mod screen;
mod sound;

use super::{
    ChatUi, Files, Media, P, Sheet, SocialHost,
    worker::reader::{self, PLACE, Show},
};
use bevy::prelude::*;
pub(super) use screen::Surface;
pub(in crate::social) use screen::{Film, Glass, Screen};
use sound::Dial;
use std::{path::PathBuf, sync::Arc, time::Duration};
use web_time::Instant;

/// How long the pictures wait for their sound before they start without it.
const PATIENCE: Duration = Duration::from_millis(1500);
/// What a preview's pictures have to fit into.
const PREVIEW: (u32, u32) = (1280, 1280);

/// What a press does to the video on the glass.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(in crate::social) enum Act {
    /// Play, hold, or play again.
    Toggle,
    /// So many milliseconds on, or back.
    Jump(i32),
    Mute,
}

enum State {
    /// For a picture that was asked for.
    Waiting,
    /// One is on the glass, and so few are behind it that it would falter.
    Shown,
    /// It can run.
    Ready,
}

/// A video that plays. Dropping it ends its process and its sound.
pub(super) struct Video {
    show: Show,
    /// How long it is, in milliseconds.
    pub ms: u32,
    /// It is to play.
    pub running: bool,
    /// Where it is, in milliseconds.
    at: f64,
    state: State,
    /// Where somebody wants to go, while the last such wish is being granted.
    wish: Option<u32>,
    dial: Arc<Dial>,
    begun: Instant,
    /// Its sound has come and is on its way out since then.
    sounding: Option<Instant>,
    screen: Option<Screen>,
    pace: Pace,
    /// Somebody has hold of its line, and it stands still meanwhile.
    held: bool,
    /// When somebody last moved.
    stirred: Instant,
    /// What its pictures have to fit into.
    room: (u32, u32),
}

impl Drop for Video {
    fn drop(&mut self) {
        self.dial.leave();
        if let (Some(screen), true) = (&self.screen, self.pace.shown > 1) {
            let (wide, high) = screen.size();
            let Pace {
                shown,
                widest,
                late,
                frames,
                ran,
                ..
            } = self.pace;
            let rate = f64::from(frames) / ran.as_secs_f64().max(0.001);
            info!(
                wide,
                high,
                shown,
                late,
                ?widest,
                ?ran,
                rate,
                "chat: a video is closed"
            );
        }
    }
}

/// How evenly its pictures came, for the log.
#[derive(Clone, Copy, Default)]
struct Pace {
    shown: u32,
    /// Pictures that came later than two of them take.
    late: u32,
    widest: Duration,
    last: Option<Instant>,
    /// Of the game, while it ran.
    frames: u32,
    ran: Duration,
}

impl Pace {
    fn beat(&mut self) {
        let now = Instant::now();
        if let Some(last) = self.last.replace(now) {
            let gap = now.duration_since(last);
            self.widest = self.widest.max(gap);
            self.late += u32::from(gap > Duration::from_millis(67));
        }
        self.shown += 1;
    }
}

impl Video {
    fn of(show: Show, ms: u32, room: (u32, u32)) -> Self {
        Self {
            show,
            ms,
            running: false,
            at: 0.,
            state: State::Waiting,
            wish: None,
            dial: Arc::default(),
            begun: Instant::now(),
            sounding: None,
            screen: None,
            pace: Pace::default(),
            held: false,
            stirred: Instant::now(),
            room,
        }
    }

    /// A received one, from its sealed bytes. It plays at once.
    pub fn received(media: Media, cipher: Arc<Vec<u8>>, room: (u32, u32)) -> Option<Self> {
        let ms = media.description.ms;
        let show = reader::received(media, cipher, room)?;
        let mut video = Self::of(show, ms, room);
        video.running = true;
        Some(video)
    }

    /// A part of a file the player chose, which stands at its start.
    fn chosen(path: PathBuf, (from, to): (u32, u32)) -> Option<Self> {
        let ms = to.saturating_sub(from);
        let show = Show::chosen(path, (from, ms), PREVIEW, PLACE)?;
        Some(Self::of(show, ms, PREVIEW))
    }

    /// Where it is, in milliseconds.
    pub fn at(&self) -> u32 {
        (self.at.max(0.) as u32).min(self.ms)
    }

    fn done(&self) -> bool {
        self.at() >= self.ms
    }

    /// It cannot be played here, and nothing of it was seen.
    fn broken(&self) -> bool {
        self.show.broken() && self.screen.is_none()
    }

    fn stir(&mut self) {
        self.stirred = Instant::now();
    }

    pub fn toggle(&mut self) {
        self.stir();
        if !self.running && self.done() {
            self.go(0);
        }
        self.running = !self.running;
    }

    /// Goes on from `ms`. A place passed on the way there is never shown.
    pub fn go(&mut self, ms: u32) {
        self.stir();
        let ms = ms.min(self.ms.saturating_sub(1));
        self.at = ms.into();
        if matches!(self.state, State::Waiting) {
            self.wish = Some(ms);
            return;
        }
        self.show.seek(ms);
        self.dial.jump(ms);
        self.state = State::Waiting;
    }

    /// The glass gives it so many pixels. Pictures made for about that many
    /// stay as they are.
    pub fn fit(&mut self, pixels: Vec2) {
        let pixels = pixels.ceil().as_uvec2();
        let (now, want) = (self.room.0.max(1), pixels.x.max(1));
        if want * 20 > now * 21 || want * 3 < now * 2 {
            self.room = (pixels.x.max(2), pixels.y.max(2));
            self.show.room(self.room);
        }
    }

    /// Whether the time may run: its first picture is there, and its sound.
    fn rolls(&self) -> bool {
        let silent = self.show.facts().is_some_and(|facts| facts.channels == 0);
        let sound = silent || self.sounding.is_some() || self.begun.elapsed() > PATIENCE;
        let ready = matches!(self.state, State::Ready);
        self.running && !self.held && ready && sound && !self.done()
    }

    /// One frame further. True once it has come to its end.
    fn step(&mut self, delta: Duration, glass: &mut Glass<'_>) -> bool {
        if matches!(self.state, State::Waiting) {
            let first = self.show.next();
            if first.is_none() && !self.show.ended() && !self.show.broken() {
                self.dial.run(false);
                return false;
            }
            self.state = State::Shown;
            if let Some(picture) = first {
                Screen::put(&mut self.screen, picture, glass);
            }
            if let Some(ms) = self.wish.take() {
                self.go(ms);
                return false;
            }
        }
        if matches!(self.state, State::Shown) && self.show.ready() {
            self.state = State::Ready;
        }
        let rolls = self.rolls();
        self.dial.run(rolls);
        if !rolls {
            self.pace.last = None;
            return false;
        }
        self.pace.frames += 1;
        self.pace.ran += delta;
        self.at = along(
            self.at,
            delta,
            self.sounding.map(|since| self.dial.heard(since.elapsed())),
        );
        if let Some(picture) = self.show.picture(self.at(), None) {
            self.pace.beat();
            Screen::put(&mut self.screen, picture, glass);
        }
        let end = self.done();
        if end {
            self.running = false;
            self.dial.run(false);
        }
        end
    }
}

/// What the sound says about the time.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Heard {
    /// This millisecond leaves the loudspeaker.
    At(f64),
    /// It is about to start.
    Soon,
    /// Nothing takes it: there is no device for it.
    Never,
}

/// The time a frame later. The sound leads it: a gap in the sound is heard by
/// everybody, and a picture that stands a little longer by nobody. It arrives
/// in pieces, so the time runs by itself and is only drawn towards it.
fn along(at: f64, delta: Duration, heard: Option<Heard>) -> f64 {
    let on = at + delta.as_secs_f64() * 1000.;
    match heard {
        Some(Heard::At(heard)) if (heard - on).abs() > 150. => heard.max(0.),
        Some(Heard::At(heard)) => {
            let share = 1. - (-delta.as_secs_f64() * 4.).exp();
            // Never back, or a picture would be asked for twice.
            (on + (heard - on) * share).max(at)
        }
        Some(Heard::Soon) => at,
        Some(Heard::Never) | None => on,
    }
}

impl Files {
    /// A video is on the glass and heard.
    pub(super) fn screening(&self) -> bool {
        self.page
            .video
            .as_ref()
            .is_some_and(|v| v.running && !self.muted)
    }

    /// What a button of the player does, or a key.
    pub(super) fn act(&mut self, act: Act) {
        match act {
            Act::Mute => self.muted = !self.muted,
            Act::Toggle => {
                if let Some(video) = &mut self.page.video {
                    video.toggle();
                }
            }
            Act::Jump(by) => {
                if let Some(video) = &mut self.page.video {
                    let to = video.at().saturating_add_signed(by);
                    video.go(to);
                }
            }
        }
        self.touch();
    }
}

/// Where the sheet's video is drawn, over the picture that stands for it.
pub(super) fn surface(c: &mut Commands, video: Option<&Video>) -> Entity {
    screen::surface(c, video.and_then(|v| v.screen.as_ref()))
}

type Surfaces<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static mut Visibility,
        Option<&'static MaterialNode<Film>>,
    ),
    With<Surface>,
>;

/// Carries the video of the sheet on, and its sound.
pub(super) fn play(
    mut c: Commands,
    time: Res<Time<Real>>,
    ui: Res<ChatUi>,
    mut host: ResMut<SocialHost>,
    images: Option<ResMut<Assets<Image>>>,
    films: Option<ResMut<Assets<Film>>>,
    mut surfaces: Surfaces,
) {
    let (Some(mut images), Some(mut films)) = (images, films) else {
        return;
    };
    let files = &mut host.bypass_change_detection().files;
    files.follow_part(&mut images);
    let film = |files: &Files| {
        let screen = files.page.video.as_ref()?.screen.as_ref()?;
        Some(screen.film().clone())
    };
    if film(files).is_none() {
        // What is drawn there is of another one.
        for (_, mut seen, _) in &mut surfaces {
            seen.set_if_neq(Visibility::Hidden);
        }
    }
    let Some(video) = &mut files.page.video else {
        return;
    };
    if ui.sheet != Some(Sheet::Media) {
        return;
    }
    if video.sounding.is_none()
        && let Some(heard) = video.show.heard()
    {
        video.sounding = Some(Instant::now());
        c.queue(sound::start(heard, video.dial.clone()));
    }
    let glass = &mut Glass {
        images: &mut images,
        films: &mut films,
    };
    // A window that stood still does not leave a part of the video out.
    let end = video.step(time.delta().min(Duration::from_millis(250)), glass);
    let broken = video.broken() && files.page.notice.is_none();
    if let Some(film) = film(files) {
        for (surface, mut seen, drawn) in &mut surfaces {
            seen.set_if_neq(Visibility::Inherited);
            if drawn.is_none_or(|drawn| drawn.0 != film) {
                c.entity(surface).insert(MaterialNode(film.clone()));
            }
        }
    }
    if broken {
        files.page.notice = Some(P::VideoUnplayable);
    }
    if end || broken {
        files.touch();
    }
}

pub(super) fn install(app: &mut App) {
    screen::install(app);
    sound::install(app);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_time_follows_the_sound_without_a_step_back() {
        let frame = Duration::from_millis(16);
        // The sound comes in pieces of 21 ms, 40 ms behind.
        let (mut at, mut steps) = (0., Vec::new());
        for n in 1..400 {
            let heard = (f64::from(n) * 16. / 21.).floor() * 21. - 40.;
            let next = along(at, frame, Some(Heard::At(heard)));
            assert!(next >= at);
            steps.push(next - at);
            at = next;
        }
        let behind = 399. * 16. - at;
        assert!((40. ..62.).contains(&behind), "{behind}");
        // And it runs evenly once it is there.
        assert!(steps[200..].iter().all(|s| (s - 16.).abs() < 2.5));
        // Far off it goes there at once: somebody held the sound.
        assert!((along(5000., frame, Some(Heard::At(2000.))) - 2000.).abs() < 1e-9);
        assert!((along(7., frame, Some(Heard::Soon)) - 7.).abs() < 1e-9);
        assert!((along(7., frame, None) - 23.).abs() < 1e-9);
    }
}
