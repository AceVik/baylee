//! The platform's own text input, for the platforms that have one.
//!
//! A canvas never raises a soft keyboard. On a phone that makes the sign-in
//! form unusable, and on desktop web it costs the player autofill, password
//! managers, IME composition and paste — all of which live in the browser's
//! `<input>`, not in the key events a game engine sees.
//!
//! So on wasm the client keeps one real, invisible `<input>` over the page.
//! Focusing a lobby field focuses it; the browser does the typing, and the
//! client reads the value back and draws it itself. Android does the same
//! with an `EditText` on the activity thread. On iOS a main-thread
//! `UITextField` owns the selection and keyboard.
//!
//! The element is *invisible*, never hidden: `display:none` and
//! `visibility:hidden` cannot hold focus, and focus is the entire point.

use baylee_client_core::lobby::FieldKind;
use bevy::prelude::Resource;

/// What the platform's input reported since the last frame.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SoftKey {
    /// The text now in the field, with the platform's own caret in it. Not a
    /// keystroke: autofill and paste both arrive as a whole new value.
    Text {
        /// What the field holds now.
        value: String,
        /// Where the caret is, as a byte offset into `value`.
        cursor: usize,
        /// The other end of the selection, when there is one.
        anchor: Option<usize>,
    },
    /// The caret moved and the text did not — an arrow key inside the
    /// element, or ⌘A.
    ///
    /// Its own variant rather than a [`SoftKey::Text`] carrying the string it
    /// already had, because a reader that wants only the text would answer an
    /// arrow key by writing back the value it was already holding — and one
    /// of those readers narrows a list and scrolls it home again.
    Caret {
        /// Where the caret is now, as a byte offset into the unchanged text.
        cursor: usize,
        /// The other end of the selection, when there is one.
        anchor: Option<usize>,
    },
    /// The keyboard's action key ("go", "return") was pressed.
    Submit,
    /// Escape was pressed while the field held the keyboard.
    ///
    /// It has to travel this way because it cannot travel the other: the
    /// `<input>` is where the focus is, so the canvas never sees the key and
    /// the client's own `Action::Cancel` never fires. Without this, the only
    /// way out of a field in a browser is the keyboard's own action key.
    Dismiss,
}

/// The platform's text input, when it has one.
#[derive(Resource, Default)]
pub struct SoftKeyboard {
    inner: Inner,
    /// A keyboard's height the test harness pretends, in physical pixels.
    pretended: u32,
}

impl SoftKeyboard {
    /// Whether this platform does the typing rather than the client.
    ///
    /// Where it does, the client must not also read raw key events, or a
    /// character would be entered twice.
    #[must_use]
    pub fn owns_typing() -> bool {
        // PLATFORM(browser, mobile): the system's keyboard writes into a field of its own.
        cfg!(any(
            target_arch = "wasm32",
            target_os = "android",
            target_os = "ios"
        ))
    }

    /// Points the input at a field and shows the keyboard.
    pub fn open(&mut self, kind: FieldKind, value: &str) {
        self.inner.open(kind, value);
    }

    /// Dismisses the keyboard.
    pub fn close(&mut self) {
        self.inner.close();
    }

    /// Physical pixels a keyboard covers at the foot of the game: what stands
    /// there has to move up. Zero where the system makes room by itself.
    #[must_use]
    pub fn covered_height(&self) -> u32 {
        self.inner.covered().max(self.pretended)
    }

    /// Lets the harness see a form over a keyboard no desktop has.
    #[cfg(feature = "dev-control")]
    pub fn pretend(&mut self, height: u32) {
        self.pretended = height;
    }

    /// What the player has done since the last frame.
    pub fn drain(&mut self) -> Vec<SoftKey> {
        self.inner.drain()
    }
}

// PLATFORM(browser, android, ios): each system brings its own keyboard and its own way to ask for
// it, and a desktop has a real one. One module each, with the same `Inner`.
#[cfg(target_os = "android")]
mod android;
#[cfg(target_os = "android")]
use android::Inner;
#[cfg(target_os = "android")]
pub(crate) use android::forward_keypad;
// PLATFORM(ios): as above.
#[cfg(target_os = "ios")]
pub(crate) mod ios;
#[cfg(target_os = "ios")]
use ios::Inner;
// PLATFORM(browser): as above.
#[cfg(target_arch = "wasm32")]
mod web;
#[cfg(target_arch = "wasm32")]
use web::Inner;
// PLATFORM(browser, mobile): as above, the desktop's.
#[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
mod none;
#[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
use none::Inner;

// PLATFORM(browser): what `web` does with an event, apart from the page so that it can be tested.
#[cfg(any(test, target_arch = "wasm32"))]
mod browser_actions;
