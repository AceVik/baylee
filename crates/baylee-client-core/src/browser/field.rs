//! The search box over the list, and the builder its gear opens.

use super::{Browser, Opening};

impl Browser {
    /// What is typed in the filter.
    #[must_use]
    pub fn filter(&self) -> &str {
        self.search.field.text()
    }

    /// The box itself — its text, its caret and its selection.
    ///
    /// What a renderer needs to draw a field rather than a string, through
    /// [`crate::textbuf::TextBuffer::segments`], which is the same door the
    /// lobby's boxes are drawn through.
    #[must_use]
    pub const fn filter_field(&self) -> &crate::textbuf::TextBuffer {
        &self.search.field
    }

    /// Narrows the list to cards whose name contains `text`.
    ///
    /// Control characters are dropped here for the same reason
    /// [`Self::push_filter`] drops them, and this is the path that needs it
    /// more: a keystroke is one character a player meant, while this is where
    /// a whole value arrives from autofill or a paste — which is exactly
    /// where a stray newline or tab comes from.
    pub fn set_filter(&mut self, text: impl Into<String>) {
        let mut text: String = text.into();
        text.retain(|c| !c.is_control());
        let end = text.len();
        self.search.field.set(&text, end, None);
    }

    /// The same, with the caret and selection the platform reports beside the
    /// value — `Lobby::set_field_at`'s shape and for its reason: an `<input>`
    /// owns both, and this writes even when the text has not changed, because
    /// moving the caret inside unchanged text is exactly what an arrow key in
    /// one does.
    ///
    /// Offsets are byte offsets into `text`, which is what a `SoftKey` is
    /// documented to carry. Dropping a control character would move every
    /// offset after it, so a value that had one is taken with the caret at the
    /// end rather than with offsets that no longer point where the platform
    /// meant.
    pub fn set_filter_state(&mut self, text: &str, cursor: usize, anchor: Option<usize>) {
        let mut clean: String = text.to_string();
        clean.retain(|c| !c.is_control());
        if clean.len() == text.len() {
            self.search.field.set(&clean, cursor, anchor);
        } else {
            let end = clean.len();
            self.search.field.set(&clean, end, None);
        }
    }

    /// Empties the box, and asks for the platform's own field to be re-seeded.
    ///
    /// A field the *browser* owns holds its own copy of the text, so emptying
    /// ours behind its back would leave the old letters on screen and put
    /// them straight back on the next keystroke. Bumping the epoch is how
    /// `browser_softkeys` is told to point the `<input>` at the new value;
    /// where the client does its own typing nothing reads it and the bump
    /// costs nothing.
    pub fn clear_filter(&mut self) {
        self.search.field.clear();
        if self.typing {
            self.typing_epoch += 1;
        }
    }

    /// Whether a field of the dialog has the keyboard: the filter box, or
    /// what is written to the assistant.
    #[must_use]
    pub const fn is_typing(&self) -> bool {
        self.typing || self.writes_to_helper()
    }

    /// Whether the filter box has the keyboard.
    ///
    /// Normally it is handed over as the panel opens and the player takes it
    /// back with `Esc` or `Enter`, after which the letters belong to the game
    /// again and the sheet can stand open through a turn. It was the other
    /// way round once — the box took the keyboard only on a click — and the
    /// price was paid in a single sitting: a search term typed into an open
    /// panel was fifteen bound letters fired at the table, one of which
    /// latched the text view on and persisted it. `K`/`B` and `Y`/`N` reach
    /// the *engine*, and there is no undo.
    ///
    /// **This half does not decide that**, and a reader who takes the
    /// paragraph above as the whole rule will be wrong on two platforms.
    /// [`Self::start_typing`] is called by the shell —
    /// `input::browser_takes_the_keyboard` in `baylee-client` — which refuses
    /// on two counts a model cannot see: a platform that owns its own typing
    /// (a phone's `<input>` is raised by a tap and by nothing else, so
    /// seizing the keyboard here would draw a focused box nobody can type
    /// into), and an ordering, which draws no filter box at all. An open
    /// panel with this `false` is therefore not a defect by itself; it is one
    /// of those two, or the player pressed `Esc`.
    #[must_use]
    pub const fn types_in_the_box(&self) -> bool {
        self.typing
    }

    /// How many times the box has been focused.
    ///
    /// A platform with its own text input (a browser's `<input>`, and the
    /// only thing that raises a phone's keyboard) has to be *pointed* at a
    /// field, and it needs an edge rather than a level to do it on.
    #[must_use]
    pub const fn typing_epoch(&self) -> u64 {
        self.typing_epoch
    }

    /// Gives the filter box the keyboard, opening the panel if it was shut.
    ///
    /// **Only** if it was shut: writing `ByHand` over a sheet a question
    /// opened is the theft [`Self::open_at`] refuses for the same reason.
    /// [`Self::answers_here`] reads the opening, so a sheet promoted this way
    /// goes on standing in front of the question with the question's own keys
    /// dead — which is what a click in the filter box did to a search prompt
    /// for as long as the box could be clicked.
    pub fn start_typing(&mut self) {
        if self.open == Opening::Shut {
            self.open = Opening::ByHand;
        }
        self.stop_writing_to_helper();
        if !self.typing {
            self.typing = true;
            self.typing_epoch += 1;
        }
    }

    /// Takes the keyboard back. The text stays.
    pub const fn stop_typing(&mut self) {
        self.typing = false;
        self.stop_writing_to_helper();
    }

    /// The builder, while the gear is open.
    #[must_use]
    pub const fn builder(&self) -> Option<&crate::filterdialog::FilterPanel> {
        self.search.panel()
    }

    /// Opens the builder on what is in the box, or closes it.
    ///
    /// Opening takes the caret out of the box, and closing does **not** give
    /// it back: a player who is done setting the filter up is looking at the
    /// list, not at a blinking bar. The box is clicked to type in it, which
    /// is what it was before the gear existed.
    pub fn toggle_builder(&mut self) {
        if self.search.panel().is_none() {
            self.stop_typing();
        }
        self.search.toggle_panel();
    }

    /// Shuts the builder, which is what a tap in the box means.
    pub fn close_builder(&mut self) {
        self.search.close_panel();
    }

    /// Does what a button in the builder means, and writes the box.
    pub fn filter_act(&mut self, act: crate::filterdialog::Act) {
        self.search.act(act);
    }

    /// One key, to whichever field holds the caret; the box being told it is
    /// done lets the keyboard go.
    pub fn gesture(&mut self, gesture: crate::cardsearch::Gesture) {
        let was = self.search.field.text().to_owned();
        if self.search.gesture(gesture) {
            self.typing = false;
        }
        if self.search.field.text() != was {
            // Another list: the walk through it begins at its first row.
            self.spot = None;
        }
    }

    /// One editing gesture in the builder's caret, and the box written after
    /// it.
    pub fn in_builder(&mut self, edit: impl FnOnce(&mut crate::filterdialog::FilterPanel)) {
        self.search.in_panel(edit);
    }

    /// One typed character, at the caret and over the selection.
    pub fn push_filter(&mut self, c: char) {
        if !c.is_control() {
            self.search.field.insert(c.encode_utf8(&mut [0u8; 4]));
        }
    }

    /// A whole run at once — a paste, or what an IME commits.
    pub fn type_text(&mut self, text: &str) {
        let mut clean: String = text.to_string();
        clean.retain(|c| !c.is_control());
        if !clean.is_empty() {
            self.search.field.insert(&clean);
        }
    }

    /// Rubs out what is selected, or the character before the caret, and says
    /// whether there was anything to rub out.
    pub fn pop_filter(&mut self) -> bool {
        let before = self.search.field.text().len();
        self.search.field.delete_back();
        self.search.field.text().len() != before
    }

    /// The same forwards — Delete.
    pub fn delete_forward(&mut self) {
        self.search.field.delete_forward();
    }

    /// Moves the caret, extending the selection when `select`.
    pub fn move_filter_caret(
        &mut self,
        step: crate::textbuf::Step,
        dir: crate::textbuf::Dir,
        select: bool,
    ) {
        self.search.field.move_caret(step, dir, select);
    }

    /// Selects the whole box — ⌘A.
    pub fn select_all_filter(&mut self) {
        self.search.field.select_all();
    }

    /// Puts the caret at a byte offset, with `anchor` the other end of a
    /// selection — what a click or a drag in the box asks for.
    pub fn place_filter_caret(&mut self, cursor: usize, anchor: Option<usize>) {
        self.search.field.place(cursor, anchor);
    }
}
