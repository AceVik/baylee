//! The browser's half: two invisible fields over the page, and what the page
//! hears of a finger.
//!
//! A phone raises its keyboard only for a focus given while the finger's own
//! event is handled, and the game answers a frame later. So the game says where
//! its fields are, and the page gives the focus itself when a finger lifts off
//! one (`Heard::tapped`). What the focus is for is settled when the game has
//! answered ([`settle`]).

use super::browser_actions::strokes::{Mods, Queue, Unit, for_the_game, lift, same_field, strokes};
use super::{FieldKind, Place, Served, SoftKey, SoftKeyboard, browser_actions::Action};
use baylee_client_core::textbuf::{TextBuffer, byte_of_utf16};
use bevy::input::InputSystems;
use bevy::input::keyboard::{KeyCode, KeyboardInput};
use bevy::prelude::{
    App, DetectChangesMut as _, Entity, IntoScheduleConfigs as _, Last, MessageWriter, PreUpdate,
    Query, Rect, ResMut, Vec2, With,
};
use bevy::window::PrimaryWindow;
use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use web_sys::{HtmlCanvasElement, HtmlElement, HtmlInputElement, HtmlTextAreaElement};

/// How far a finger may slip and still have tapped, in the page's pixels.
const SLIP: f64 = 12.0;
/// How long a finger rests on a field to paste, in milliseconds.
const HOLD: f64 = 500.0;
/// Frames the game has to answer a tap with a field that has the caret.
const ANSWER: u8 = 30;
/// Frames a field may forget to say that it has the caret.
const GRACE: u8 = 3;
/// Frames the field with an owner's caret may be out of sight, as while its form
/// is drawn anew. After them a sheet covers it, and the keyboard goes. A field
/// that reads keys says for itself that it is there.
const COVERED: u8 = 15;
/// Frames of silence after which what the game holds is written back.
const QUIET: u8 = 2;
/// The same while an input method composes, whose words are its own: only for
/// a field the game has emptied or found full, which ends the composition.
const COMPOSED: u8 = 20;

/// The browser back end.
#[derive(Default)]
pub(super) struct Inner {
    /// The elements, once the page has been reached. `SendWrapper` because a
    /// Bevy resource must be `Send + Sync` and a DOM handle belongs to the
    /// thread that made it — of which wasm has exactly one.
    page: Option<send_wrapper::SendWrapper<Page>>,
    /// What was last handed to an owner, so an unchanged field is not
    /// reported every frame. `None` until the first drain after an
    /// [`Inner::open`], which must report whatever the element says even when
    /// it says what was opened with: opening puts the browser's caret at the
    /// end of the value, and a buffer still holding the caret from the last
    /// visit to that field would draw one in a place the browser will not
    /// type at.
    last: Option<Seen>,
}

/// An element's text and caret as they were last read.
struct Seen {
    value: String,
    cursor: usize,
    anchor: Option<usize>,
}

/// Whom the page's focus is for.
#[derive(Default)]
enum Session {
    #[default]
    Nobody,
    /// One of the owners: it reads the `<input>`.
    Owner,
    /// A field that reads keys: the `<textarea>` types for it.
    Served {
        place: Place,
        /// Whether it has lines, and a paste may bring some.
        lines: bool,
        /// Frames since it last said so.
        silent: u8,
    },
}

/// What the page's listeners know and have heard.
#[derive(Default)]
struct Heard {
    session: Session,
    /// At most one command for an owner's field after its final text update.
    action: Action,
    /// Keys for the game.
    queue: Queue,
    /// What the `<textarea>` held when it was last looked at.
    held: TextBuffer,
    /// An input method is at work: nothing is written into the element.
    composing: bool,
    /// Frames since the element or a key said something.
    quiet: u8,
    /// The last pointer was a finger or a pen.
    finger: bool,
    /// The focus was given under a finger, and nobody has taken it since.
    raised: bool,
    /// Frames left for the game to say which field a tap, or the Enter that
    /// leads on to the next one, was for. Otherwise a caret that comes to a
    /// field (a new screen gives one) raises no keyboard and keeps none.
    asked: u8,
    /// Whether the field with the caret reads keys, for the next tap.
    serves: bool,
    /// Where the game's fields are, on the unmoved page.
    fields: Vec<Rect>,
    /// The one of them that has an owner's caret, where the game knows.
    caret: Option<Rect>,
    /// The field that was tapped.
    at: Option<Rect>,
    /// It is the one with the owner's caret, as the game said.
    known: bool,
    /// Frames that this one has been out of sight.
    covered: u8,
    /// How far the page is moved up.
    lifted: f64,
    /// Where a finger tapped beside every field.
    beside: Option<Vec2>,
    /// Where and when the finger came down.
    down: Option<(f64, f64, f64)>,
    /// The owner closed the input under a finger: it goes when that lifts.
    leaving: bool,
    /// What the clipboard gave for a finger that rested on a field.
    paste: Option<String>,
}

type Listener = Closure<dyn FnMut(web_sys::Event)>;

/// The elements, and the listeners that have to outlive them.
struct Page {
    input: HtmlInputElement,
    area: HtmlTextAreaElement,
    canvas: Option<HtmlCanvasElement>,
    heard: Rc<RefCell<Heard>>,
    /// Dropping one detaches it.
    _listeners: Vec<Listener>,
    /// Stands in for the canvas's own `focus` while a field has it: winit asks
    /// for the focus at every press, and a phone's keyboard would go down.
    keep: Closure<dyn FnMut()>,
}

/// What the two elements have in common.
trait Field: AsRef<HtmlElement> {
    fn value(&self) -> String;
    fn write(&self, value: &str);
    fn selection(&self) -> (Option<u32>, Option<u32>, bool);
    fn select(&self, start: u32, end: u32, backward: bool);
}

macro_rules! field {
    ($element:ty) => {
        impl Field for $element {
            fn value(&self) -> String {
                <$element>::value(self)
            }
            fn write(&self, value: &str) {
                self.set_value(value);
            }
            fn selection(&self) -> (Option<u32>, Option<u32>, bool) {
                (
                    self.selection_start().ok().flatten(),
                    self.selection_end().ok().flatten(),
                    self.selection_direction()
                        .ok()
                        .flatten()
                        .is_some_and(|way| way == "backward"),
                )
            }
            fn select(&self, start: u32, end: u32, backward: bool) {
                let way = if backward { "backward" } else { "forward" };
                let _ = self.set_selection_range_with_direction(start, end, way);
            }
        }
    };
}
field!(HtmlInputElement);
field!(HtmlTextAreaElement);

/// The value and the caret together, because a caret is an offset into a
/// particular string and the two must be read on the same frame.
fn read(field: &impl Field) -> Seen {
    let value = field.value();
    let units: usize = value.chars().map(char::len_utf16).sum();
    // An element that will not say — one whose type the selection API does not
    // apply to, or one the page has not laid out yet — is read as a caret after
    // the text, which is where setting a value leaves it.
    let at = |offset: Option<u32>| {
        offset
            .and_then(|o| usize::try_from(o).ok())
            .unwrap_or(units)
            .min(units)
    };
    let (start, end, backward) = field.selection();
    let head = byte_of_utf16(&value, at(start));
    let tail = byte_of_utf16(&value, at(end));
    // `selectionStart` is always the lower of the two offsets, so which end of
    // a selection the caret sits at is a third question with an answer of its
    // own. Without it, ⇧← from the end of a field draws the caret on the far
    // side of everything it just selected.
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

/// The same words with the same caret: two buffers count their changes apart.
fn same(a: &TextBuffer, b: &TextBuffer) -> bool {
    (a.text(), a.cursor(), a.selection()) == (b.text(), b.cursor(), b.selection())
}

/// Writes what the game holds into the element, caret and all.
fn show(field: &impl Field, held: &TextBuffer) {
    let units = |at: usize| {
        let before = held.text()[..at]
            .chars()
            .map(char::len_utf16)
            .sum::<usize>();
        u32::try_from(before).unwrap_or(u32::MAX)
    };
    if field.value() != held.text() {
        field.write(held.text());
    }
    let caret = held.cursor();
    let selected = held.selection().unwrap_or(caret..caret);
    field.select(
        units(selected.start),
        units(selected.end),
        !selected.is_empty() && caret == selected.start,
    );
}

fn window() -> Option<web_sys::Window> {
    web_sys::window()
}

fn has_focus(element: &HtmlElement) -> bool {
    window()
        .and_then(|window| window.document())
        .and_then(|document| document.active_element())
        .is_some_and(|active| active.is_same_node(Some(element)))
}

/// Whether something covers a good part of the page.
fn keyboard_is_up() -> bool {
    let Some(window) = window() else {
        return false;
    };
    let whole = window.inner_height().ok().and_then(|it| it.as_f64());
    match (window.visual_viewport(), whole) {
        (Some(view), Some(whole)) => view.height() < whole * 0.85,
        _ => false,
    }
}

/// The page's field `id`, made when the page does not bring it.
///
/// `page.css` styles both, but the client has to run in a page it did not
/// write too, so each carries its own styling for that case.
fn element<E: JsCast + AsRef<HtmlElement>>(kind: &str, id: &str) -> Option<E> {
    /// Invisible, focusable, and out of the way. 16px keeps iOS from zooming
    /// the page when the field takes focus, and at the top nothing has to be
    /// scrolled for it.
    const STYLE: &str = "position:fixed;left:0;top:0;width:1px;height:1px;\
         padding:0;border:0;outline:none;opacity:0;font-size:16px;resize:none;\
         background:transparent;color:transparent;caret-color:transparent;";
    let document = window()?.document()?;
    if let Some(found) = document.get_element_by_id(id) {
        return found.dyn_into().ok();
    }
    let made: E = document.create_element(kind).ok()?.dyn_into().ok()?;
    let html: &HtmlElement = made.as_ref();
    html.set_id(id);
    // Through the CSSOM, not a `style` attribute: a page whose policy has no
    // `'unsafe-inline'` style (#327, `scripts/server/play.caddy`) refuses the
    // attribute and leaves this one alone.
    html.style().set_css_text(STYLE);
    document.body()?.append_child(html).ok()?;
    Some(made)
}

/// Tells the browser what a field is for: the keyboard's layout, autofill and
/// correction all follow it.
fn describe(element: &HtmlElement, kind: FieldKind) {
    let (mode, complete, enter) = match kind {
        FieldKind::Url => ("url", "off", "go"),
        // No address keyboard any more (#269): a username is letters,
        // digits and three separators, which the plain one has.
        FieldKind::Username => ("text", "username", "go"),
        FieldKind::Name => ("text", "nickname", "go"),
        FieldKind::Password => ("text", "current-password", "go"),
        // A password manager offers to *make* one here rather than
        // putting the account's existing password back into the form
        // that is creating the account.
        FieldKind::NewPassword => ("text", "new-password", "go"),
        // Masked, and nobody's credential: a room's password belongs to
        // the table, so a manager has nothing to offer and should not
        // ask to remember what is typed.
        FieldKind::Secret => ("text", "off", "go"),
        FieldKind::Prose => ("text", "off", "enter"),
        FieldKind::Message => ("text", "off", "send"),
    };
    let prose = matches!(kind, FieldKind::Prose | FieldKind::Message);
    let (correct, capitals, spell) = if prose {
        ("on", "sentences", "true")
    } else {
        ("off", "off", "false")
    };
    for (name, value) in [
        ("inputmode", mode),
        ("autocomplete", complete),
        ("enterkeyhint", enter),
        ("autocorrect", correct),
        ("autocapitalize", capitals),
        ("spellcheck", spell),
    ] {
        let _ = element.set_attribute(name, value);
    }
}

impl Page {
    fn new() -> Option<Self> {
        let input: HtmlInputElement = element("input", "baylee-text-input")?;
        let area: HtmlTextAreaElement = element("textarea", "baylee-text-area")?;
        let canvas = window()?
            .document()?
            .query_selector("canvas")
            .ok()?
            .and_then(|canvas| canvas.dyn_into().ok());
        let mut page = Self {
            input,
            area,
            canvas,
            heard: Rc::default(),
            _listeners: Vec::new(),
            keep: Closure::new(|| {}),
        };
        page.listen();
        Some(page)
    }

    fn on(
        &mut self,
        target: &web_sys::EventTarget,
        names: &[&str],
        capture: bool,
        hear: impl FnMut(web_sys::Event) + 'static,
    ) {
        let hear = Listener::new(hear);
        for name in names {
            let _ = target.add_event_listener_with_callback_and_bool(
                name,
                hear.as_ref().unchecked_ref(),
                capture,
            );
        }
        self._listeners.push(hear);
    }

    fn listen(&mut self) {
        let fields: [web_sys::EventTarget; 2] = [
            self.input.clone().unchecked_into(),
            self.area.clone().unchecked_into(),
        ];
        for field in &fields {
            let heard = Rc::clone(&self.heard);
            self.on(field, &["keydown"], false, move |event| {
                heard.borrow_mut().key(event.unchecked_ref());
            });
            let heard = Rc::clone(&self.heard);
            self.on(field, &["beforeinput"], false, move |event| {
                heard.borrow_mut().breaks_a_line(event.unchecked_ref());
            });
            let heard = Rc::clone(&self.heard);
            self.on(
                field,
                &["compositionstart", "compositionend", "blur"],
                false,
                move |event| {
                    let mut heard = heard.borrow_mut();
                    heard.composing = event.type_() == "compositionstart";
                    heard.quiet = 0;
                    if event.type_() == "blur" {
                        heard.raised = false;
                    }
                },
            );
        }
        let (heard, area) = (Rc::clone(&self.heard), self.area.clone());
        self.on(&fields[1], &["input"], false, move |_| {
            heard.borrow_mut().changed(&area);
        });
        // A phone's keyboard moves the caret without a key.
        if let Some(document) = window().and_then(|window| window.document()) {
            let (heard, area) = (Rc::clone(&self.heard), self.area.clone());
            self.on(&document, &["selectionchange"], false, move |_| {
                let mut heard = heard.borrow_mut();
                if !heard.composing && area.value() == heard.held.text() && has_focus(&area) {
                    heard.changed(&area);
                }
            });
        }
        let heard = Rc::clone(&self.heard);
        self.on(&fields[1], &["paste"], false, move |event| {
            let pasted: &web_sys::ClipboardEvent = event.unchecked_ref();
            let text = pasted
                .clipboard_data()
                .and_then(|data| data.get_data("text/plain").ok())
                .filter(|text| !text.is_empty());
            let mut heard = heard.borrow_mut();
            if let (Session::Served { lines, .. }, Some(text)) = (&heard.session, text) {
                let unit = Unit::pasted(&text, *lines);
                event.prevent_default();
                heard.queue.push([unit]);
            }
        });
        let Some(window) = window() else {
            return;
        };
        let heard = Rc::clone(&self.heard);
        self.on(&window, &["pointerdown"], true, move |event| {
            let event: &web_sys::PointerEvent = event.unchecked_ref();
            let mut heard = heard.borrow_mut();
            heard.finger = event.pointer_type() != "mouse";
            heard.down = Some((
                f64::from(event.client_x()),
                f64::from(event.client_y()),
                event.time_stamp(),
            ));
        });
        // A finger's own event is `touchend`: Safari raises the keyboard for a
        // focus given there, and a focus it gave no keyboard for is kept, so it
        // must not be given in an earlier one. A pen has none of its own.
        let (heard, input, area) = (
            Rc::clone(&self.heard),
            self.input.clone(),
            self.area.clone(),
        );
        self.on(&window, &["touchend", "pointerup"], true, move |event| {
            let (x, y) = if let Some(touch) = event.dyn_ref::<web_sys::TouchEvent>() {
                let Some(finger) = touch.changed_touches().get(0) else {
                    return;
                };
                (f64::from(finger.client_x()), f64::from(finger.client_y()))
            } else {
                let pointer: &web_sys::PointerEvent = event.unchecked_ref();
                if pointer.pointer_type() != "pen" {
                    return;
                }
                (f64::from(pointer.client_x()), f64::from(pointer.client_y()))
            };
            if !event
                .target()
                .is_some_and(|target| target.has_type::<HtmlCanvasElement>())
            {
                heard.borrow_mut().down = None;
                return;
            }
            let tapped = heard.borrow_mut().tapped(x, y, event.time_stamp());
            let Some(Tapped { serves, held }) = tapped else {
                return;
            };
            // Focus and blur are heard at once: nothing is borrowed here.
            let field: &HtmlElement = if serves { &area } else { &input };
            // A keyboard can be put away and leave the focus behind; only a new
            // focus brings it back.
            if has_focus(field) && !keyboard_is_up() {
                let _ = field.blur();
            }
            if !has_focus(field) {
                let _ = field.focus();
            }
            // No mouse is made up from this finger, which would press beside the
            // field and take the focus along.
            event.prevent_default();
            heard.borrow_mut().raised = true;
            if held {
                fetch(&heard);
            }
        });
        let heard = Rc::clone(&self.heard);
        self.on(
            &window,
            &["touchcancel", "pointercancel"],
            true,
            move |_| {
                heard.borrow_mut().down = None;
            },
        );
        let coarse = window.match_media("(pointer: coarse)").ok().flatten();
        self.heard.borrow_mut().finger = coarse.is_some_and(|query| query.matches());
    }

    /// Gives a field the focus, and keeps the canvas from taking it back.
    fn focus(&self, field: &HtmlElement, keep: bool) {
        if let Some(canvas) = &self.canvas {
            if keep {
                let _ = web_sys::js_sys::Reflect::set(canvas, &"focus".into(), self.keep.as_ref());
            } else {
                let _ = web_sys::js_sys::Reflect::delete_property(canvas, &"focus".into());
            }
        }
        if !has_focus(field) {
            let _ = field.focus();
        }
    }

    /// Gives the canvas its focus back, and with it the keys.
    fn leave(&self) {
        // Clearing matters: the value is a password as often as not, and a
        // blurred field keeps whatever was left in it.
        self.input.set_value("");
        self.area.set_value("");
        self.give_back();
    }

    /// The same, with the field left as it is: a tap on it goes on there.
    fn give_back(&self) {
        let had = has_focus(&self.input) || has_focus(&self.area);
        let _ = self.input.blur();
        let _ = self.area.blur();
        if let Some(canvas) = &self.canvas {
            let _ = web_sys::js_sys::Reflect::delete_property(canvas, &"focus".into());
            if had {
                let _ = canvas.focus();
            }
        }
    }

    /// Moves the page so that the tapped field stands above the keyboard, and
    /// puts the keyboard away once the field is out of sight.
    ///
    /// Nothing moves under a finger, or it would lift beside what it pressed.
    fn lift(&self) {
        let mut heard = self.heard.borrow_mut();
        if heard.is_touched() {
            return;
        }
        // A finger that lifted off a field wants the keys to stay.
        if std::mem::take(&mut heard.leaving)
            && heard.asked == 0
            && matches!(heard.session, Session::Nobody)
        {
            drop(heard);
            self.leave();
            heard = self.heard.borrow_mut();
        }
        let owned = matches!(heard.session, Session::Owner);
        let caret = heard.caret.filter(|_| owned);
        heard.known = owned && (caret.is_some() || heard.known);
        let now = caret.or_else(|| {
            let at = heard.at.filter(|_| !heard.known)?;
            same_field(at, &heard.fields)
        });
        if now.is_none() && heard.known && heard.raised {
            heard.covered += 1;
            if heard.covered > COVERED {
                (heard.at, heard.known, heard.covered) = (None, false, 0);
                drop(heard);
                self.give_back();
                heard = self.heard.borrow_mut();
            }
        } else {
            heard.covered = 0;
        }
        heard.at = now.or(heard.at);
        let up = match (heard.at, window().and_then(|it| it.visual_viewport())) {
            (Some(at), Some(view)) if heard.raised => lift(
                f64::from(at.min.y),
                f64::from(at.max.y),
                view.offset_top(),
                view.height(),
            ),
            _ => 0.0,
        };
        #[allow(clippy::float_cmp)] // whole pixels
        if up != heard.lifted
            && let Some(canvas) = &self.canvas
        {
            heard.lifted = up;
            let style = canvas.style();
            let _ = if up > 0.0 {
                style.set_property("transform", &format!("translateY(-{up}px)"))
            } else {
                style.remove_property("transform").map(drop)
            };
        }
    }
}

/// What a finger that lifted off a field asks for.
struct Tapped {
    /// The field with the caret reads keys.
    serves: bool,
    /// The finger rested on it: it wants what is on the clipboard.
    held: bool,
}

impl Heard {
    fn key(&mut self, event: &web_sys::KeyboardEvent) {
        let mods = Mods {
            control: event.ctrl_key(),
            shift: event.shift_key(),
            alt: event.alt_key(),
            meta: event.meta_key(),
        };
        let (key, composing, legacy) = (event.key(), event.is_composing(), event.key_code());
        self.quiet = 0;
        if self.raised && matches!(key.as_str(), "Enter" | "Tab") {
            self.asked = ANSWER;
        }
        let unit = for_the_game(&key, &event.code(), mods, composing, legacy, event.repeat());
        let taken = match self.session {
            // An owner reads the keys that end its field for itself, and leaves
            // the caret's to the element. The rest is nobody's but the game's.
            Session::Owner | Session::Nobody => {
                let own = self.action.listen(&key, composing, legacy, event.repeat());
                let rest = unit.filter(|unit| !own && of_no_field(unit.code));
                let took = own || rest.is_some();
                self.queue.push(rest);
                took
            }
            Session::Served { .. } => {
                let took = unit.is_some();
                self.queue.push(unit);
                took
            }
        };
        if taken {
            // Avoid a native form submission, a field reset and a lost focus.
            event.prevent_default();
        }
    }

    /// Some keyboards send no key for Enter, only the line break it would make.
    fn breaks_a_line(&mut self, event: &web_sys::InputEvent) {
        if event.is_composing()
            || !matches!(
                event.input_type().as_str(),
                "insertLineBreak" | "insertParagraph"
            )
        {
            return;
        }
        event.prevent_default();
        if let Session::Served { .. } = self.session {
            self.queue
                .push(for_the_game("Enter", "", Mods::default(), false, 0, false));
        } else {
            self.action.listen("Enter", false, 0, false);
        }
    }

    /// The `<textarea>` holds something else, or its caret moved.
    fn changed(&mut self, area: &HtmlTextAreaElement) {
        let Session::Served { lines, .. } = self.session else {
            return;
        };
        let now = read(area);
        let mut holds = TextBuffer::new("");
        holds.set(&now.value, now.cursor, now.anchor);
        // The page tells of a caret this client has put there, too.
        if same(&holds, &self.held) {
            return;
        }
        self.quiet = 0;
        self.queue.push(strokes(&self.held, &holds, lines));
        self.held = holds;
    }

    /// Whether a finger is on the page.
    fn is_touched(&self) -> bool {
        self.finger && self.down.is_some()
    }

    /// A finger lifted at `x`, `y`: on a field, or beside all of them.
    fn tapped(&mut self, x: f64, y: f64, now: f64) -> Option<Tapped> {
        let (from_x, from_y, since) = self.down.take()?;
        if (x - from_x).hypot(y - from_y) > SLIP {
            return None;
        }
        #[allow(clippy::cast_possible_truncation)] // a place on a screen
        let point = Vec2::new(x as f32, (y + self.lifted) as f32);
        let Some(field) = self.fields.iter().find(|field| field.contains(point)) else {
            if self.raised {
                self.beside = Some(point);
            }
            return None;
        };
        self.at = Some(*field);
        self.known = false;
        self.asked = ANSWER;
        self.paste = None;
        Some(Tapped {
            serves: self.serves,
            held: now - since >= HOLD,
        })
    }
}

/// Keys that mean the same whichever field has the caret.
fn of_no_field(code: KeyCode) -> bool {
    use KeyCode::{F1, F2, F3, F4, F6, F7, F8, F9, F10, Tab};
    matches!(code, Tab | F1 | F2 | F3 | F4 | F6 | F7 | F8 | F9 | F10)
}

/// Asks for the clipboard's text, still under the finger: Safari shows its own
/// "Paste" for it, others ask once.
fn fetch(heard: &Rc<RefCell<Heard>>) {
    let Some(window) = window() else {
        return;
    };
    let clipboard = window.navigator().clipboard();
    // A page that is not served over https has none.
    if clipboard.is_undefined() {
        return;
    }
    let (asked, heard) = (clipboard.read_text(), Rc::clone(heard));
    wasm_bindgen_futures::spawn_local(async move {
        if let Ok(text) = wasm_bindgen_futures::JsFuture::from(asked).await {
            heard.borrow_mut().paste = text.as_string().filter(|text| !text.is_empty());
        }
    });
}

/// Hands the game the keys of this frame.
fn hear(
    mut keys: ResMut<SoftKeyboard>,
    window_of: Query<Entity, With<PrimaryWindow>>,
    mut out: MessageWriter<KeyboardInput>,
) {
    let (Some(page), Ok(entity)) = (keys.inner.page(), window_of.single()) else {
        return;
    };
    let mut heard = page.heard.borrow_mut();
    if heard.queue.is_empty() {
        return;
    }
    heard.quiet = 0;
    let (pressed, paste) = heard.queue.frame(entity);
    out.write_batch(pressed);
    if let (Some(text), Some(window)) = (paste, window()) {
        // `boot.js` keeps it for the field, which fetches the clipboard's text.
        let given = web_sys::CustomEventInit::new();
        given.set_detail(&JsValue::from_str(&text));
        if let Ok(event) = web_sys::CustomEvent::new_with_event_init_dict("baylee:paste", &given) {
            let _ = window.dispatch_event(&event);
        }
    }
}

/// Gives the page's focus to the field that has the caret, writes back what the
/// game made of the text, and takes the focus away when nobody wants it.
fn settle(mut keys: ResMut<SoftKeyboard>) {
    let keys = keys.bypass_change_detection();
    let served = keys.served.clone();
    let Some(page) = keys.inner.page() else {
        return;
    };
    page.serve(served.as_ref());
    page.lift();
}

impl Page {
    fn serve(&self, served: Option<&Served>) {
        let mut heard = self.heard.borrow_mut();
        heard.serves = served.is_some();
        heard.quiet = heard.quiet.saturating_add(1);
        let waited = heard.asked == 1;
        heard.asked = heard.asked.saturating_sub(1);
        let Some(served) = served else {
            let leaves = match &mut heard.session {
                Session::Served { silent, .. } => {
                    *silent += 1;
                    *silent > GRACE
                }
                // The finger lifted off a field that is covered, or dead.
                Session::Nobody => waited,
                Session::Owner => {
                    if let Some(text) = heard.paste.take() {
                        // The caret goes behind it, counted as the page counts.
                        let from = self.input.selection_start().ok().flatten().unwrap_or(0);
                        let _ = self.input.set_range_text(&text);
                        let end = from + u32::try_from(text.encode_utf16().count()).unwrap_or(0);
                        Field::select(&self.input, end, end, false);
                    }
                    false
                }
            };
            if leaves {
                heard.session = Session::Nobody;
                heard.queue.forget();
                heard.paste = None;
                heard.at = None;
                drop(heard);
                self.leave();
            }
            return;
        };
        let lines = matches!(served.kind, FieldKind::Prose | FieldKind::Message);
        let mut wants = TextBuffer::new("");
        wants.set(&served.text, served.cursor, served.anchor);
        if let Session::Served { place, silent, .. } = &mut heard.session
            && *place == served.place
        {
            *silent = 0;
            if let Some(text) = heard.paste.take() {
                heard.queue.push([Unit::pasted(&text, lines)]);
            }
            let (patience, differs) = if heard.composing {
                (COMPOSED, wants.text() != heard.held.text())
            } else {
                (QUIET, !same(&wants, &heard.held))
            };
            if differs && heard.quiet >= patience && heard.queue.is_empty() {
                heard.held = wants.clone();
                show(&self.area, &wants);
            }
            let finger = heard.finger;
            drop(heard);
            if !finger {
                self.focus(&self.area, true);
            }
            return;
        }
        heard.session = Session::Served {
            place: served.place,
            lines,
            silent: 0,
        };
        heard.queue.forget();
        heard.held = wants.clone();
        // Under a finger a caret that came by itself raises no keyboard. The
        // element is filled all the same: the tap gives it the focus, and what
        // is typed may be there before the game has drawn another frame.
        let (raised, waits) = (heard.finger, heard.finger && heard.asked == 0);
        heard.asked = 0;
        drop(heard);
        if waits {
            self.leave();
        }
        describe(&self.area, served.kind);
        show(&self.area, &wants);
        self.input.set_value("");
        if waits {
            return;
        }
        self.focus(&self.area, true);
        // Moving on from the other element was heard as a loss.
        self.heard.borrow_mut().raised = raised;
    }
}

impl Inner {
    pub(super) const SERVES_KEYS: bool = true;

    pub(super) fn install(app: &mut App) {
        app.add_systems(PreUpdate, hear.before(InputSystems))
            .add_systems(Last, settle);
    }

    fn page(&mut self) -> Option<&Page> {
        if self.page.is_none() {
            self.page = Page::new().map(send_wrapper::SendWrapper::new);
        }
        self.page.as_deref()
    }

    /// The page is not told how much of it a keyboard covers.
    #[allow(clippy::unused_self)] // the other back ends know
    pub(super) fn covered(&self) -> u32 {
        0
    }

    pub(super) fn open(&mut self, kind: FieldKind, value: &str) {
        // Not `Some(value)`: the first drain after opening has to report,
        // whatever the element then says. See the field.
        let last = self.last.take();
        let Some(page) = self.page() else {
            return;
        };
        // Deliberately not `type=email`. `selectionStart` and its siblings
        // apply to the text, search, tel, url and password types and to no
        // others (HTML, "do not apply"), so an e-mail field is a field whose
        // caret cannot be read — and this client draws the caret itself.
        page.input.set_type(match kind {
            FieldKind::Url => "url",
            FieldKind::Password | FieldKind::NewPassword | FieldKind::Secret => "password",
            _ => "text",
        });
        describe(&page.input, kind);
        // The tapped field was filled before the tap, and holds what was typed
        // since: that is the newer.
        let held = page.input.value();
        let newer = last.is_some_and(|last| last.value == value) && held != value;
        if !newer {
            page.input.set_value(value);
        }
        let (finger, asked) = {
            let mut heard = page.heard.borrow_mut();
            heard.session = Session::Owner;
            heard.action = Action::default();
            (heard.finger, std::mem::take(&mut heard.asked) > 0)
        };
        if finger && !asked {
            // The caret came by itself. The keyboard waits for a tap.
            page.leave();
            page.input.set_value(value);
        } else {
            page.focus(&page.input, finger);
            page.heard.borrow_mut().raised = finger;
        }
    }

    pub(super) fn close(&mut self) {
        self.last = None;
        let Some(page) = self.page() else {
            return;
        };
        {
            let mut heard = page.heard.borrow_mut();
            let Session::Owner = heard.session else {
                return;
            };
            heard.session = Session::Nobody;
            heard.at = None;
            heard.leaving = heard.is_touched();
            if heard.leaving {
                return;
            }
        }
        page.leave();
    }

    pub(super) fn drain(&mut self) -> Vec<SoftKey> {
        let Some((seen, action)) = self.page().and_then(|page| {
            let mut heard = page.heard.borrow_mut();
            matches!(heard.session, Session::Owner)
                .then(|| (read(&page.input), std::mem::take(&mut heard.action)))
        }) else {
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

    // `settle` sees to it, and keeps a keyboard that is up.
    pub(super) fn yields(&mut self) {}
    /// By mouse a field has the keyboard as long as it has the caret; under a
    /// finger it takes a tap to raise one.
    pub(super) fn reopens(&mut self) -> bool {
        self.page().is_some_and(|page| !page.heard.borrow().finger)
    }
    pub(super) fn wants_fields(&mut self) -> bool {
        self.page().is_some_and(|page| page.heard.borrow().finger)
    }

    pub(super) fn fields_are(&mut self, fields: Vec<Rect>, caret: Option<Rect>) {
        let scale = density();
        let on_page = |it: Rect| Rect::from_corners(it.min / scale, it.max / scale);
        if let Some(page) = self.page() {
            let mut heard = page.heard.borrow_mut();
            heard.fields = fields.into_iter().map(on_page).collect();
            heard.caret = caret.map(on_page);
        }
    }

    pub(super) fn tapped_beside(&mut self) -> Option<Vec2> {
        let point = self.page()?.heard.borrow_mut().beside.take()?;
        Some(point * density())
    }

    pub(super) fn rest(&mut self) {
        if let Some(page) = self.page() {
            page.give_back();
        }
    }
}

/// The window's pixels to each of the page's.
#[allow(clippy::cast_possible_truncation)] // a small factor
fn density() -> f32 {
    window().map_or(1.0, |window| window.device_pixel_ratio() as f32)
}
