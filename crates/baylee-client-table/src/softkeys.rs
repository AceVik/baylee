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
//! `UITextField` or `UITextView` owns the selection and keyboard.
//!
//! The element is *invisible*, never hidden: `display:none` and
//! `visibility:hidden` cannot hold focus, and focus is the entire point.
//!
//! # Two ways to a field
//!
//! The lobby, the deck builder, the pile's filter and the log's search take the
//! text whole: they [`SoftKeyboard::by`] an [`Owner`] open the input, and read
//! [`SoftKey`]s. Every other field reads keys, and only says each frame that it
//! has the caret and what it holds ([`SoftKeyboard::serve`]). A page or an app
//! turns what its input takes into those same keys (`strokes`), so a field's
//! limits, its suggestions, Enter and Escape are written once. Such a
//! field stands over whatever is behind it: while one is served, the owners
//! hear nothing.

use baylee_client_core::lobby::FieldKind;
use baylee_client_core::textbuf::TextBuffer;
use bevy::prelude::{App, DetectChangesMut as _, First, Rect, ResMut, Resource, Vec2};

/// A keyboard that lies over the window, and what the view has to do about it. A
/// page moves its canvas itself, and a desktop has no such keyboard.
trait Overlay {
    /// Pixels of the window that it covers, at the foot.
    fn covered(&self) -> u32 {
        0
    }
    /// How far up the view has to be to show the tapped field, as it was last
    /// laid out: a chat that already stands on the keyboard needs nothing.
    fn raise(&self) -> f32 {
        0.0
    }
    /// That is how far up it is now.
    fn raised(&mut self, _by: f32) {}
    /// A finger is on the screen.
    fn is_touched(&self) -> bool {
        false
    }
}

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

/// Who took the input to read whole texts from it. What one of them typed never
/// reaches another, and none closes the input over another's head.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Owner {
    /// The lobby's fields and the deck builder's.
    Lobby,
    /// The filter over a pile, or over the names of cards.
    Pile,
    /// The search in the game's log.
    Log,
}

/// The fields that read keys, from the table up: of two that say they have the
/// caret in one frame the upper one is right.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Place {
    /// What a question searches: the card or the type to name.
    Chooser,
    /// A row of the filter over a pile.
    PileRow,
    /// What is written to the assistant beside a pile.
    Helper,
    /// A row of the deck builder's filter.
    BuilderRow,
    /// The chat's message.
    Chat,
    /// The search over the chat's people and rooms.
    ChatFind,
    /// The search in what was said.
    ChatHistory,
    /// The chat's one-line question: a name, a room.
    ChatEntry,
    /// A field of the shell's kit, and a line of the administration's forms.
    Shell,
    /// The question to the log's assistant.
    Assistant,
    /// The report form.
    Report,
}

impl Place {
    /// Whether it is one of the chat's.
    #[must_use]
    pub const fn is_the_chats(self) -> bool {
        matches!(
            self,
            Self::Chat | Self::ChatFind | Self::ChatHistory | Self::ChatEntry
        )
    }

    /// Whether whoever opens it asks to write in it. A chat is opened to be read,
    /// and half the glass under a keyboard is no answer to that.
    #[must_use]
    pub const fn opens_to_write(self) -> bool {
        matches!(self, Self::ChatFind | Self::ChatHistory | Self::ChatEntry)
    }
}

/// A field that reads keys and has the caret, as it says itself every frame.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Served {
    /// Which it is.
    pub place: Place,
    /// What a keyboard should know about it.
    pub kind: FieldKind,
    /// What it holds.
    pub text: String,
    /// Where its caret stands, in bytes.
    pub cursor: usize,
    /// The selection's other end.
    pub anchor: Option<usize>,
}

/// The platform's text input, when it has one.
#[derive(Resource, Default)]
pub struct SoftKeyboard {
    inner: Inner,
    /// A keyboard's height the test harness pretends, in physical pixels.
    pretended: u32,
    /// Where the test harness pretends that a finger tapped beside every field.
    tapped: Option<Vec2>,
    owner: Option<Owner>,
    /// Who had the input when a field stood over it, or asked for it since; the
    /// latter gets it in any case.
    waiting: Option<(Owner, bool)>,
    served: Option<Served>,
    /// Whether a field was served in the frame before: which of a frame's
    /// systems runs first is not settled.
    was_served: bool,
    /// Whether the chat's box is typed in, or was when the finger came down that
    /// is still there: the chat's window grows over nothing under a finger.
    chat: bool,
}

/// The input in the hands of one [`Owner`].
pub struct Hold<'a> {
    keys: &'a mut SoftKeyboard,
    owner: Owner,
}

impl Hold<'_> {
    /// Points the input at a field and shows the keyboard.
    pub fn open(&mut self, kind: FieldKind, value: &str) {
        if self.may_open() {
            self.keys.inner.open(kind, value);
        }
    }

    /// Dismisses the keyboard, if it is this owner's.
    pub fn close(&mut self) {
        self.keys.waiting.take_if(|(owner, _)| *owner == self.owner);
        if self.keys.owner == Some(self.owner) {
            self.keys.owner = None;
            self.keys.inner.close();
        }
    }

    /// The player put the keyboard away. The caret stays in the field, and with
    /// it an editor that a real keyboard's keys go through.
    pub fn put_away(&mut self) {
        if !self.keys.inner.takes_real_keys() {
            self.close();
        }
    }

    /// Whether the field that stood over this one is gone, and the input has to
    /// be opened again.
    pub fn returned(&mut self) -> bool {
        !self.keys.stands_over()
            && self
                .keys
                .waiting
                .take_if(|(owner, _)| *owner == self.owner)
                .is_some_and(|(_, asked)| asked || self.keys.inner.reopens())
    }

    /// What the player has done since the last frame.
    pub fn drain(&mut self) -> Vec<SoftKey> {
        if self.keys.owner == Some(self.owner) {
            self.keys.inner.drain()
        } else {
            Vec::new()
        }
    }

    /// What the field holds, told after what was typed has gone into it. A cross
    /// or an Escape empties a field without anybody typing, and the platform's
    /// editor has to forget the words as well.
    pub fn follow(&mut self, value: &str, typed: bool) {
        if self.keys.owner == Some(self.owner) {
            self.keys.inner.follow(value, typed);
        }
    }

    /// Takes the input, unless a field that reads keys stands over this one.
    fn may_open(&mut self) -> bool {
        if self.keys.stands_over() {
            self.keys.waiting = Some((self.owner, true));
            return false;
        }
        self.keys.waiting = None;
        self.keys.owner = Some(self.owner);
        true
    }
}

/// Sets the platform's text input up.
pub(crate) fn install(app: &mut App) {
    app.init_resource::<SoftKeyboard>()
        .add_systems(First, |mut keys: ResMut<SoftKeyboard>| {
            keys.bypass_change_detection().next();
        });
    Inner::install(app);
}

impl SoftKeyboard {
    /// A frame begins, and every field says anew whether it has the caret.
    fn next(&mut self) {
        let served = self.served.take();
        self.was_served = served.is_some();
        let chat = served.is_some_and(|it| it.place.is_the_chats());
        let stays = self.inner.is_touched() && self.inner.covered() > 0;
        self.chat = chat || (self.chat && stays);
    }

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

    /// The input for one that reads whole texts from it.
    pub fn by(&mut self, owner: Owner) -> Hold<'_> {
        Hold { keys: self, owner }
    }

    /// Drops what was typed, whoever's it is.
    pub fn discard(&mut self) {
        self.inner.drain();
    }

    /// Lets the harness see a form over a keyboard no desktop has.
    #[cfg(feature = "dev-control")]
    pub fn pretend(&mut self, height: u32) {
        self.pretended = height;
    }

    /// Lets a test tap beside every field, on whatever else is at `point`.
    #[cfg(feature = "dev-control")]
    pub fn pretend_tap(&mut self, point: Vec2) {
        self.tapped = Some(point);
    }

    /// Says that a field which reads keys has the caret, and what it holds: once
    /// a frame, after it has read them. It loses the input by saying nothing.
    pub fn serve(&mut self, place: Place, kind: FieldKind, field: &TextBuffer) {
        if let Some(owner) = self.owner.take() {
            self.waiting = Some((owner, false));
            self.inner.yields();
        }
        if self
            .served
            .as_ref()
            .is_some_and(|other| other.place > place)
        {
            return;
        }
        let selection = field.selection();
        let cursor = field.cursor();
        self.served = Some(Served {
            place,
            kind,
            text: field.text().to_owned(),
            cursor,
            anchor: selection.map(|it| if it.start == cursor { it.end } else { it.start }),
        });
    }

    /// The field that said it has the caret in this frame.
    #[must_use]
    pub fn served(&self) -> Option<&Served> {
        self.served.as_ref()
    }

    /// Whether [`Self::fields_are`] is of any use: only to a page, and only
    /// under a finger.
    pub fn wants_fields(&mut self) -> bool {
        self.inner.wants_fields()
    }

    /// Where the fields on the screen are, in the window's pixels: a page may
    /// raise a phone's keyboard only while the finger's own event is handled, and
    /// has to know then whether it lifted off a field. `caret` is the one an
    /// owner's caret stands in, or that of the chat's question, if that is known.
    pub fn fields_are(&mut self, fields: Vec<Rect>, caret: Option<Rect>) {
        self.inner.fields_are(fields, caret);
    }

    /// Where a finger tapped beside every field, in the window's pixels, while
    /// the keyboard was up.
    pub fn tapped_beside(&mut self) -> Option<Vec2> {
        self.tapped.take().or_else(|| self.inner.tapped_beside())
    }

    /// Puts the keyboard away and leaves the caret where it is.
    pub fn rest(&mut self) {
        self.pretended = 0;
        self.inner.rest();
    }

    /// Makes room for an answer the player waits for. A keyboard that covers
    /// nothing is none on the screen, and whoever types on a real one types on.
    pub fn uncover(&mut self) {
        if self.inner.covered().max(self.pretended) > 0 {
            self.rest();
        }
    }

    /// Physical pixels that a keyboard over a field of the lobby covers: its form
    /// makes room by itself.
    #[must_use]
    pub fn covered_height(&self) -> u32 {
        if self.stands_over() {
            0
        } else if self.owner == Some(Owner::Lobby) {
            self.inner.covered().max(self.pretended)
        } else {
            self.pretended
        }
    }

    /// Physical pixels that a keyboard over one of the chat's boxes covers: its
    /// window stands on it.
    #[must_use]
    pub fn covers_the_chat(&self) -> u32 {
        let typed_in = (self.served.as_ref()).is_some_and(|it| it.place.is_the_chats());
        if self.chat || typed_in {
            self.inner.covered().max(self.pretended)
        } else {
            0
        }
    }

    /// How far up everything has to be, in the window's pixels, to show the field
    /// that is typed in, unless it is one of the lobby's own.
    #[must_use]
    pub fn raise(&self) -> f32 {
        if self.owner == Some(Owner::Lobby) {
            0.0
        } else {
            self.inner.raise()
        }
    }

    /// That is how far up it is now.
    pub fn raised(&mut self, by: f32) {
        self.inner.raised(by);
    }

    /// Whether a finger is on the screen. What it pressed must not move away
    /// from under it, or it lifts beside.
    #[must_use]
    pub fn is_touched(&self) -> bool {
        self.inner.is_touched()
    }

    fn stands_over(&self) -> bool {
        self.was_served || self.served.is_some()
    }
}

// PLATFORM(browser, android, ios): each system brings its own keyboard and its own way to ask for
// it, and a desktop has a real one. One module each, with the same `Inner`.
#[cfg(target_os = "android")]
mod android;
#[cfg(target_os = "android")]
use android::Inner;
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

// How a finger and a system's own field reach the game's: no system is named in
// it, so it is built and tested everywhere, and each platform uses its part.
#[allow(dead_code)]
mod browser_actions;
#[allow(dead_code)]
mod fields;
#[allow(dead_code)]
mod relay;
#[allow(dead_code)]
mod strokes;
// PLATFORM(mobile): an app's editor is asked how it stands, where a page is told.
#[cfg(any(target_os = "android", target_os = "ios"))]
mod app;

#[cfg(test)]
mod tests;
