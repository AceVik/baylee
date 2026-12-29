use super::{FieldKind, SoftKey, browser_actions::Action};
use std::{cell::Cell, rc::Rc};

/// The browser back end: one `<input>`, focused and read every frame.
#[derive(Default)]
pub(super) struct Inner {
    /// The element, once the page has been reached. `SendWrapper` because a
    /// Bevy resource must be `Send + Sync` and a DOM handle belongs to the
    /// thread that made it — of which wasm has exactly one.
    element: Option<send_wrapper::SendWrapper<Element>>,
    /// What was last handed to the lobby, so an unchanged field is not
    /// reported every frame. `None` until the first drain after an
    /// [`Inner::open`], which must report whatever the element says even when
    /// it says what was opened with: opening puts the browser's caret at the
    /// end of the value, and a buffer still holding the caret from the last
    /// visit to that field would draw one in a place the browser will not
    /// type at.
    last: Option<Seen>,
    /// Whether the input currently holds focus.
    open: bool,
}

/// The element's text and caret as they were last read.
struct Seen {
    value: String,
    cursor: usize,
    anchor: Option<usize>,
}

/// The element, and the listener that has to outlive it.
struct Element {
    input: web_sys::HtmlInputElement,
    /// At most one command for this field after its final text update.
    action: Rc<Cell<Action>>,
    /// Dropping this detaches the callback, so it is kept for exactly as long
    /// as the element is.
    _keydown: wasm_bindgen::closure::Closure<dyn FnMut(web_sys::KeyboardEvent)>,
}

impl Element {
    /// The value and the caret together, because a caret is an offset into a
    /// particular string and the two must be read on the same frame.
    fn read(&self) -> Seen {
        let value = self.input.value();
        let units: usize = value.chars().map(char::len_utf16).sum();
        // An element that will not say — one whose type the selection API
        // does not apply to, or one the page has not laid out yet — is read
        // as a caret after the text, which is where setting a value leaves
        // it.
        let at = |offset: Option<u32>| {
            offset
                .and_then(|o| usize::try_from(o).ok())
                .unwrap_or(units)
                .min(units)
        };
        let start = at(self.input.selection_start().ok().flatten());
        let end = at(self.input.selection_end().ok().flatten());
        let backward = self
            .input
            .selection_direction()
            .ok()
            .flatten()
            .is_some_and(|d| d == "backward");
        let head = baylee_client_core::textbuf::byte_of_utf16(&value, start);
        let tail = baylee_client_core::textbuf::byte_of_utf16(&value, end);
        // `selectionStart` is always the lower of the two offsets, so which
        // end of a selection the caret sits at is a third question with an
        // answer of its own. Without it, ⇧← from the end of a field draws the
        // caret on the far side of everything it just selected.
        let (cursor, anchor) = if head == tail {
            (head, None)
        } else if backward {
            (head, Some(tail))
        } else {
            (tail, Some(head))
        };
        Seen {
            value,
            cursor,
            anchor,
        }
    }
}

impl Inner {
    /// The input, created on first use.
    ///
    /// `index.html` styles `#baylee-text-input`, but the client has to run in
    /// a page it did not write too, so it creates the element when it is
    /// missing and carries its own styling for that case.
    fn element(&mut self) -> Option<&Element> {
        use wasm_bindgen::JsCast as _;

        if self.element.is_none() {
            /// The element the page is expected to provide, and the id used
            /// for the one created here when it does not.
            const ID: &str = "baylee-text-input";
            /// Invisible, focusable, and out of the way. 16px keeps iOS from
            /// zooming the page when the field takes focus.
            const STYLE: &str = "position:fixed;left:0;bottom:0;width:1px;height:1px;\
                 padding:0;border:0;outline:none;opacity:0;font-size:16px;\
                 background:transparent;color:transparent;caret-color:transparent;";

            let document = web_sys::window()?.document()?;
            let input: web_sys::HtmlInputElement =
                if let Some(found) = document.get_element_by_id(ID) {
                    found.dyn_into().ok()?
                } else {
                    let made: web_sys::HtmlInputElement =
                        document.create_element("input").ok()?.dyn_into().ok()?;
                    made.set_id(ID);
                    // Through the CSSOM, not a `style` attribute: a page
                    // whose policy has no `'unsafe-inline'` style (#327,
                    // `scripts/server/play.caddy`) refuses the attribute and
                    // leaves this one alone.
                    made.style().set_css_text(STYLE);
                    let _ = made.set_attribute("autocapitalize", "off");
                    let _ = made.set_attribute("autocorrect", "off");
                    let _ = made.set_attribute("spellcheck", "false");
                    document.body()?.append_child(&made).ok()?;
                    made
                };
            let action = Rc::new(Cell::new(Action::default()));
            let pending = Rc::clone(&action);
            let keydown = wasm_bindgen::closure::Closure::<dyn FnMut(web_sys::KeyboardEvent)>::new(
                move |event: web_sys::KeyboardEvent| {
                    let mut action = pending.get();
                    if action.listen(
                        &event.key(),
                        event.is_composing(),
                        event.key_code(),
                        event.repeat(),
                    ) {
                        // Avoid a native form submission or field reset.
                        event.prevent_default();
                        pending.set(action);
                    }
                },
            );
            let _ =
                input.add_event_listener_with_callback("keydown", keydown.as_ref().unchecked_ref());
            self.element = Some(send_wrapper::SendWrapper::new(Element {
                input,
                action,
                _keydown: keydown,
            }));
        }
        self.element.as_deref()
    }

    /// The page is not told how much of it a keyboard covers.
    #[allow(clippy::unused_self)] // the other back ends know
    pub(super) fn covered(&self) -> u32 {
        0
    }

    pub(super) fn open(&mut self, kind: FieldKind, value: &str) {
        // Autofill only works when the browser is told what the field is for,
        // and the keyboard layout follows the same hint.
        let (input_type, mode, complete) = match kind {
            // Deliberately not `type=email`. `selectionStart` and its
            // siblings apply to the text, search, tel, url and password types
            // and to no others (HTML, "do not apply"), so an e-mail field is
            // a field whose caret cannot be read — and this client draws the
            // caret itself. `inputmode` is what actually raises the address
            // keyboard on a phone; the type was buying the browser's own
            // validation on a form that does its own.
            FieldKind::Url => ("url", "url", "off"),
            // No address keyboard any more (#269): a username is letters,
            // digits and three separators, which the plain one has.
            FieldKind::Username => ("text", "text", "username"),
            FieldKind::Name => ("text", "text", "nickname"),
            FieldKind::Password => ("password", "text", "current-password"),
            // A password manager offers to *make* one here rather than
            // putting the account's existing password back into the form
            // that is creating the account.
            FieldKind::NewPassword => ("password", "text", "new-password"),
            // Masked, and nobody's credential: a room's password belongs to
            // the table, so a manager has nothing to offer and should not
            // ask to remember what is typed.
            FieldKind::Secret => ("password", "text", "off"),
        };
        // Not `Some(value)`: the first drain after opening has to report,
        // whatever the element then says. See the field.
        self.last = None;
        let Some(element) = self.element() else {
            return;
        };
        element.input.set_type(input_type);
        let _ = element.input.set_attribute("inputmode", mode);
        let _ = element.input.set_attribute("autocomplete", complete);
        let _ = element.input.set_attribute("enterkeyhint", "go");
        element.input.set_value(value);
        element.action.take();
        let _ = element.input.focus();
        self.open = true;
    }

    pub(super) fn close(&mut self) {
        if !self.open {
            return;
        }
        self.open = false;
        self.last = None;
        if let Some(element) = self.element() {
            // Clearing matters: the value is a password as often as not, and
            // a blurred input keeps whatever was left in it.
            element.input.set_value("");
            let _ = element.input.blur();
        }
    }

    pub(super) fn drain(&mut self) -> Vec<SoftKey> {
        if !self.open {
            return Vec::new();
        }
        // Read everything out before touching `self` again: the element is
        // borrowed from it.
        let Some((seen, action)) = self.element().map(|e| (e.read(), e.action.take())) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        match &self.last {
            // The text stands and only the caret moved, which is an arrow
            // key or a ⌘A and is not a change of value to anyone.
            Some(last) if last.value == seen.value => {
                if (last.cursor, last.anchor) != (seen.cursor, seen.anchor) {
                    out.push(SoftKey::Caret {
                        cursor: seen.cursor,
                        anchor: seen.anchor,
                    });
                }
            }
            _ => out.push(SoftKey::Text {
                value: seen.value.clone(),
                cursor: seen.cursor,
                anchor: seen.anchor,
            }),
        }
        self.last = Some(seen);
        out.extend(action.event());
        out
    }
}
