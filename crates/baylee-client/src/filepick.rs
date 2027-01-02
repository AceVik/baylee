//! The one way to choose a file: the system's own dialog, on a desktop and in
//! the browser (`rfd`) and on Android (`filepick/android.rs`); for the player's
//! profile picture and a deck to import.
//!
//! A screen asks through [`Desk::ask`] and finds the answer in
//! [`Desk::take`] some frames later. [`run`] opens the dialog on the main
//! thread, which macOS asks for, and polls it once a frame, so neither a
//! frame nor the network waits for the player. The file is untrusted: it is
//! read off the main thread and never past [`Kind::most`] bytes, and whoever
//! asked checks what it holds.
//!
//! On Linux the desktop portal shows the dialog. Where no portal answers the
//! crate says the same as for a dialog that was closed, only at once; no
//! person closes one within [`NOBODY`] seconds, so that is
//! [`Answer::NoDialog`], and the button's screen says that dropping and
//! pasting still work.
//
// PLATFORM-TODO(ios): `UIDocumentPickerViewController`: `rfd` has no back end
// for it, so `AVAILABLE` is false there.

#![cfg_attr(any(target_os = "android", target_os = "ios"), allow(dead_code))]

use baylee_client_core::social::ChatPhrase;
use bevy::prelude::*;

/// Whether this build can open the dialog.
pub(crate) const AVAILABLE: bool = dialog::AVAILABLE;

/// An answer without a file that comes back faster than this many seconds
/// was nobody's.
const NOBODY: f64 = 0.4;

/// What a file is chosen for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// PLATFORM(browser): a page has no session at Central to send a picture with.
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
pub(crate) enum Kind {
    /// The player's profile picture.
    Picture,
    /// A private message, a picture or a video. Only what was coded anew
    /// leaves the picker.
    Chat,
    /// A deck list to import.
    Deck,
}

/// What the chat's dialog is called: videos are only named where one can be
/// chosen.
pub(crate) const fn title() -> ChatPhrase {
    if VIDEOS.is_empty() {
        ChatPhrase::MediaPicture
    } else {
        ChatPhrase::MediaPick
    }
}

/// The endings of the videos this system reads (`baylee_video::source`). Where
/// there are none, no video can be chosen.
///
/// PLATFORM-TODO(android): Media3 would read them, and there is no reader.
pub(crate) const VIDEOS: &[&str] = if cfg!(target_os = "macos") {
    &["mp4", "mov", "m4v", "3gp"]
} else if cfg!(target_os = "linux") {
    &[
        "mp4", "mov", "m4v", "webm", "mkv", "avi", "3gp", "mpg", "mpeg", "ts", "mts", "m2ts", "wmv",
    ]
} else {
    &[]
};

impl Kind {
    /// The endings the dialog offers.
    fn endings(self) -> Vec<&'static str> {
        match self {
            Self::Picture => vec!["png", "jpg", "jpeg", "webp"],
            Self::Chat => [
                &["png", "jpg", "jpeg", "webp", "gif", "avif", "apng"],
                VIDEOS,
            ]
            .concat(),
            Self::Deck => vec!["txt", "dek", "dec", "csv", "json"],
        }
    }

    /// The most bytes read.
    pub(crate) const fn most(self) -> u64 {
        match self {
            Self::Picture => baylee_client_core::picture::MAX_FILE,
            Self::Chat => 40_000_000,
            Self::Deck => baylee_client_core::deckbuilder::transfer::MAX_FILE,
        }
    }
}

/// What the player answered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Answer {
    /// This file's bytes.
    Chosen(Vec<u8>),
    /// A video for the chat, by its ending. It is far too large to be read
    /// here, and only the process that looks into it opens it.
    // PLATFORM(browser): a page has no paths.
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    Video(std::path::PathBuf),
    /// The dialog was closed.
    Nothing,
    /// It is larger than [`Kind::most`].
    TooLarge,
    /// It could not be read.
    Unreadable,
    /// The system has no dialog to show.
    NoDialog,
}

/// Where a screen asks, and where the answer waits for it.
#[derive(Debug, Default)]
pub(crate) struct Desk {
    ask: Option<(Kind, &'static str)>,
    /// What the screen that asked still waits for.
    awaited: Option<Kind>,
    answer: Option<(Kind, Answer)>,
}

impl Desk {
    /// Opens the dialog under `title`, unless one is open.
    pub(crate) fn ask(&mut self, kind: Kind, title: &'static str) {
        self.answer = None;
        self.awaited = Some(kind);
        self.ask = Some((kind, title));
    }

    /// Whether whoever asked for this kind still waits: on a quiet frame no
    /// screen has to [`Self::leave`].
    pub(crate) fn awaits(&self, kind: Kind) -> bool {
        self.awaited == Some(kind)
    }

    /// The screen that asked is left. The system's dialog cannot be taken
    /// back, and a document may be slow to read, but what comes of it now is
    /// nobody's: not the same screen's either, when it is opened again.
    pub(crate) fn leave(&mut self, kind: Kind) {
        if self.awaits(kind) {
            *self = Self::default();
        }
    }

    /// Brings the answer, if somebody waits for it.
    fn bring(&mut self, kind: Kind, answer: Answer) -> bool {
        let awaited = self.awaits(kind);
        if awaited {
            self.answer = Some((kind, answer));
        }
        awaited
    }

    /// The answer to the last [`Self::ask`] for this kind, once.
    pub(crate) fn take(&mut self, kind: Kind) -> Option<Answer> {
        let (_, answer) = self.answer.take_if(|(of, _)| *of == kind)?;
        self.awaited = None;
        Some(answer)
    }

    /// Whether [`Self::take`] would answer, for a reader that must not mark
    /// the lobby changed on a quiet frame.
    pub(crate) fn answered(&self, kind: Kind) -> bool {
        self.answer.as_ref().is_some_and(|(of, _)| *of == kind)
    }

    #[cfg(test)]
    pub(crate) fn answer_for_test(&mut self, kind: Kind, answer: Answer) {
        self.awaited = Some(kind);
        assert!(self.bring(kind, answer));
    }

    /// The answer to a question asked before; whether anybody waited for it.
    #[cfg(test)]
    pub(crate) fn late_for_test(&mut self, kind: Kind, answer: Answer) -> bool {
        self.bring(kind, answer)
    }
}

/// Whether a file dropped on the window reaches the client: a desktop
/// window's, never a browser's canvas or a phone.
pub(crate) const fn takes_drops() -> bool {
    clipboard::DESKTOP
}

// PLATFORM(browser, mobile): only desktop windows receive files and clipboard images.
#[cfg(any(windows, target_os = "macos", target_os = "linux"))]
pub(crate) mod clipboard;
#[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
pub(crate) mod clipboard {
    pub(super) const DESKTOP: bool = false;
    // PLATFORM(browser): no native worker in a page.
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    pub(crate) fn paste() -> super::Answer {
        super::Answer::Nothing
    }
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    pub(crate) fn copy(_: &image::RgbaImage) -> bool {
        false
    }
}

/// A chosen, dropped or copied file: its bytes, or where it is.
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
pub(crate) fn chosen(path: &std::path::Path, kind: Kind) -> Answer {
    let ending = path.extension().and_then(|ending| ending.to_str());
    let video = ending.is_some_and(|e| VIDEOS.iter().any(|known| e.eq_ignore_ascii_case(known)));
    if kind == Kind::Chat && video {
        // What is no file would be found out much later.
        return match std::fs::canonicalize(path) {
            Ok(path) if path.is_file() => Answer::Video(path),
            _ => Answer::Unreadable,
        };
    }
    read(path, kind.most())
}

/// Reads a file, never past `most` bytes: one that was chosen, and one that
/// was dropped.
pub(crate) fn read(path: &std::path::Path, most: u64) -> Answer {
    // Opening a pipe or a device could wait forever.
    if !std::fs::metadata(path).is_ok_and(|about| about.is_file()) {
        return Answer::Unreadable;
    }
    std::fs::File::open(path).map_or(Answer::Unreadable, |file| bounded(file, most))
}

/// What `from` holds, never past `most` bytes.
fn bounded(from: impl std::io::Read, most: u64) -> Answer {
    use std::io::Read as _;
    let mut bytes = Vec::new();
    match from.take(most + 1).read_to_end(&mut bytes) {
        Ok(_) if bytes.len() as u64 > most => Answer::TooLarge,
        Ok(_) => Answer::Chosen(bytes),
        Err(_) => Answer::Unreadable,
    }
}

/// What an answer without a file means, `waited` seconds after the question.
fn without_a_file(waited: f64) -> Answer {
    if cfg!(target_os = "linux") && waited < NOBODY {
        Answer::NoDialog
    } else {
        Answer::Nothing
    }
}

// PLATFORM(android): Java's picker, not `rfd`'s dialog.
#[cfg(target_os = "android")]
#[path = "filepick/android.rs"]
pub(crate) mod dialog;

// PLATFORM-TODO(ios): the picker named above.
#[cfg(not(any(
    windows,
    target_os = "macos",
    target_os = "linux",
    target_os = "android",
    target_arch = "wasm32"
)))]
mod dialog {
    pub(super) const AVAILABLE: bool = false;

    pub(super) fn install(_: &mut bevy::prelude::App) {}
}

#[cfg(any(
    windows,
    target_os = "macos",
    target_os = "linux",
    target_arch = "wasm32"
))]
mod dialog {
    use super::{Answer, Kind, bring, without_a_file};
    use crate::lobby::LobbyState;
    use bevy::prelude::*;
    use bevy::window::{PrimaryWindow, RawHandleWrapper};
    use std::future::Future;
    use std::pin::Pin;
    use std::task::{Context, Poll, Waker};

    pub(super) const AVAILABLE: bool = true;

    /// The open dialog, then the read. Not `Send`: it stays on the main
    /// thread.
    type Waiting = Pin<Box<dyn Future<Output = Option<Answer>>>>;

    /// The dialog that is open, if one is.
    #[derive(Default)]
    pub(super) struct Open(Option<(Kind, f64, Waiting)>);

    async fn read(file: rfd::FileHandle, kind: Kind) -> Answer {
        // PLATFORM(browser): a page is handed the bytes, never a path.
        #[cfg(not(target_arch = "wasm32"))]
        {
            let path = file.path().to_owned();
            blocking::unblock(move || super::chosen(&path, kind)).await
        }
        #[cfg(target_arch = "wasm32")]
        {
            #[allow(clippy::cast_precision_loss)] // 25 MB at most
            if file.inner().size() > kind.most() as f64 {
                return Answer::TooLarge;
            }
            Answer::Chosen(file.read().await)
        }
    }

    fn open(kind: Kind, title: &str, window: Option<&RawHandleWrapper>) -> Waiting {
        let mut dialog = rfd::AsyncFileDialog::new()
            .set_title(title)
            .add_filter(title, &kind.endings());
        // Windows would otherwise open it behind a full-screen window. macOS
        // finds the window itself, and the portal needs none.
        if cfg!(windows)
            && let Some(window) = window
        {
            // SAFETY: a window handle may only be used on the main thread.
            // `run` holds a non-send resource, so it runs there, and
            // `set_parent` copies the handle out before this returns.
            dialog = dialog.set_parent(&unsafe { window.get_handle() });
        }
        let chosen = dialog.pick_file();
        Box::pin(async move { Some(read(chosen.await?, kind).await) })
    }

    pub(super) fn run(
        mut open_now: NonSendMut<Open>,
        state: Option<ResMut<LobbyState>>,
        window: Query<&RawHandleWrapper, With<PrimaryWindow>>,
        time: Res<Time<Real>>,
    ) {
        let Some(mut state) = state else {
            return;
        };
        let now = time.elapsed_secs_f64();
        if state.files.ask.is_some()
            && let Some((kind, title)) = state.bypass_change_detection().files.ask.take()
            && open_now.0.is_none()
        {
            open_now.0 = Some((kind, now, open(kind, title, window.iter().next())));
        }
        let Some((kind, since, waiting)) = &mut open_now.0 else {
            return;
        };
        let Poll::Ready(answer) = waiting
            .as_mut()
            .poll(&mut Context::from_waker(Waker::noop()))
        else {
            return;
        };
        let answer = answer.unwrap_or_else(|| without_a_file(now - *since));
        bring(&mut state, *kind, answer);
        open_now.0 = None;
    }

    pub(super) fn install(app: &mut App) {
        app.init_non_send::<Open>().add_systems(Update, run);
    }
}

/// Hands the answer to the screen that asked. One nobody waits for changes
/// nothing the lobby draws.
fn bring(state: &mut ResMut<crate::lobby::LobbyState>, kind: Kind, answer: Answer) {
    if state.bypass_change_detection().files.bring(kind, answer) {
        state.set_changed();
    }
}

/// Opens what a screen asked for and brings the answer back.
pub(crate) fn install(app: &mut App) {
    // A test answers for itself: the system's own window must never open there.
    if !cfg!(test) {
        dialog::install(app);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What is read is bounded, and only a file is read.
    #[test]
    fn a_file_is_read_up_to_its_bound() {
        let dir = std::env::temp_dir().join(format!("baylee-pick-{}", uuid::Uuid::now_v7()));
        std::fs::create_dir(&dir).expect("a directory");
        let path = dir.join("picture.png");
        std::fs::write(&path, [7; 100]).expect("written");
        assert_eq!(read(&path, 100), Answer::Chosen(vec![7; 100]));
        assert_eq!(read(&path, 99), Answer::TooLarge);
        assert_eq!(read(&dir, 99), Answer::Unreadable);
        assert_eq!(read(&dir.join("gone"), 99), Answer::Unreadable);
        std::fs::remove_dir_all(&dir).expect("cleared");
    }

    /// An answer waits for the screen that asked, and is taken once.
    #[test]
    fn a_video_stays_where_it_is() {
        let dir = std::env::temp_dir().join(format!("baylee-pick-{}", uuid::Uuid::now_v7()));
        std::fs::create_dir(&dir).unwrap();
        let path = dir.join("Clip.MP4");
        assert_eq!(chosen(&path, Kind::Picture), Answer::Unreadable);
        std::fs::write(&path, b"film").unwrap();
        let bytes = Answer::Chosen(b"film".to_vec());
        assert_eq!(chosen(&path, Kind::Picture), bytes);
        let expected = if VIDEOS.is_empty() {
            bytes
        } else {
            Answer::Video(std::fs::canonicalize(&path).unwrap())
        };
        assert_eq!(chosen(&path, Kind::Chat), expected);
        if !VIDEOS.is_empty() {
            // A folder can be called like one.
            std::fs::create_dir(dir.join("folder.mov")).unwrap();
            assert_eq!(
                chosen(&dir.join("folder.mov"), Kind::Chat),
                Answer::Unreadable
            );
        }
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn an_answer_goes_to_whoever_asked() {
        let mut desk = Desk::default();
        desk.answer_for_test(Kind::Deck, Answer::Nothing);
        assert_eq!(desk.take(Kind::Picture), None);
        assert!(desk.answered(Kind::Deck) && !desk.answered(Kind::Picture));
        assert_eq!(desk.take(Kind::Deck), Some(Answer::Nothing));
        assert_eq!(desk.take(Kind::Deck), None);
        // A new question forgets an answer nobody took.
        desk.answer_for_test(Kind::Deck, Answer::TooLarge);
        desk.ask(Kind::Deck, "Import");
        assert!(!desk.answered(Kind::Deck));
    }

    /// The dialog outlives the screen it was opened from, and a document from
    /// far away arrives when it likes.
    #[test]
    fn an_answer_that_comes_after_its_screen_was_left_is_nobodys() {
        let mut desk = Desk::default();
        desk.ask(Kind::Deck, "Import");
        desk.leave(Kind::Picture);
        assert!(desk.awaits(Kind::Deck), "another screen was left");
        desk.leave(Kind::Deck);
        assert!(!desk.bring(Kind::Deck, Answer::Nothing));
        assert_eq!(desk.take(Kind::Deck), None);
        // One that was there already goes as well.
        desk.ask(Kind::Deck, "Import");
        assert!(desk.bring(Kind::Deck, Answer::Nothing));
        desk.leave(Kind::Deck);
        assert_eq!(desk.take(Kind::Deck), None);
        // The next question is the next one's.
        desk.ask(Kind::Picture, "Picture");
        assert!(!desk.bring(Kind::Deck, Answer::Nothing));
        assert!(desk.bring(Kind::Picture, Answer::Nothing));
        assert_eq!(desk.take(Kind::Picture), Some(Answer::Nothing));
        assert!(!desk.bring(Kind::Picture, Answer::Nothing), "answered once");
    }

    /// Only on Linux can the system have no dialog, and only an answer
    /// quicker than a person tells it.
    #[test]
    fn a_missing_portal_is_told_from_a_closed_dialog() {
        assert_eq!(without_a_file(3.0), Answer::Nothing);
        let at_once = without_a_file(0.05);
        assert_eq!(at_once == Answer::NoDialog, cfg!(target_os = "linux"));
    }
}
