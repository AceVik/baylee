//! UIKit owns composition and the selection. Only the main-thread system
//! touches its objects. The regular Bevy resource contains plain text.
//!
//! A field that reads keys has a text view of several lines, whose Return key
//! comes as the line break it makes.
use super::relay::{Order, Relay};
use super::strokes::span;
use super::{FieldKind, SoftKey, SoftKeyboard};
use crate::hud::scale::{SafeEdges, follow_the_window};
use baylee_client_core::textbuf::TextBuffer;
use bevy::prelude::*;
use objc2::runtime::{AnyObject, Bool, ProtocolObject, Sel};
use objc2::{MainThreadMarker, msg_send, rc::Retained, sel};
use objc2_foundation::NSString;
use objc2_ui_kit::{
    UIApplication, UIControlEvents, UIKeyboardType, UIReturnKeyType, UITextAutocapitalizationType,
    UITextAutocorrectionType, UITextField, UITextInput, UITextView, UIView,
};
use zeroize::Zeroizing;

fn install(app: &mut App) {
    app.init_resource::<SafeEdges>()
        .insert_non_send(Editor::default())
        .add_systems(
            PreUpdate,
            sync.before(follow_the_window).before(super::app::hear),
        );
    super::app::install(app);
}

#[derive(Default)]
pub(super) struct Inner {
    active: bool,
    closing: bool,
    request: Option<Request>,
    covered: u32,
    event: Option<SoftKey>,
    /// What the editor is to hold instead of what it was last seen with.
    write: Option<(TextBuffer, TextBuffer)>,
    /// The clipboard's text is to go in.
    paste: bool,
    pub(super) relay: Relay,
}

struct Request {
    kind: Option<FieldKind>,
    text: Zeroizing<String>,
    /// Where the selection began and ends, of a field that reads keys.
    caret: Option<(usize, usize)>,
}

/// A line for whoever reads whole texts, and a view of several for a field that
/// reads keys: only its Return key says anything.
enum Pad {
    Line(Retained<UITextField>),
    Lines(Retained<UITextView>),
}

impl Pad {
    fn view(&self) -> &UIView {
        match self {
            Self::Line(field) => field,
            Self::Lines(area) => area,
        }
    }

    fn input(&self) -> &ProtocolObject<dyn UITextInput> {
        match self {
            Self::Line(field) => ProtocolObject::from_ref(&**field),
            Self::Lines(area) => ProtocolObject::from_ref(&**area),
        }
    }

    fn text(&self) -> Zeroizing<String> {
        Zeroizing::new(match self {
            Self::Line(field) => field.text().map(|t| t.to_string()).unwrap_or_default(),
            Self::Lines(area) => area.text().to_string(),
        })
    }

    fn set_text(&self, text: Option<&str>) {
        let text = text.map(NSString::from_str);
        match self {
            Self::Line(field) => field.setText(text.as_deref()),
            Self::Lines(area) => area.setText(text.as_deref()),
        }
    }

    /// Selects from where a selection began to the caret, in UTF-16 units.
    fn select(&self, (from, caret): (usize, usize)) {
        let input = self.input();
        let (begin, end) = (input.beginningOfDocument(), input.endOfDocument());
        let at = |units: usize| {
            isize::try_from(units)
                .ok()
                .and_then(|units| input.positionFromPosition_offset(&begin, units))
                .unwrap_or_else(|| end.clone())
        };
        let range =
            input.textRangeFromPosition_toPosition(&at(from.min(caret)), &at(from.max(caret)));
        input.setSelectedTextRange(range.as_deref());
    }
}

#[derive(Default)]
struct Editor {
    field: Option<Pad>,
    kind: Option<FieldKind>,
    previous: Option<(Zeroizing<String>, usize, Option<usize>)>,
}

impl super::Hold<'_> {
    /// The punctuation layout includes digits, a colon and a Done key.
    pub fn open_number(&mut self, value: &str, _time: bool) {
        if self.may_open() {
            self.keys.inner.relay.gives_up();
            self.keys.inner.begin(None, value, None);
        }
    }
}

impl Inner {
    #[allow(clippy::unused_self)] // Android's editor is the one that does
    pub(super) fn takes_real_keys(&self) -> bool {
        false
    }

    #[allow(clippy::unused_self)] // here a field is opened again with its words
    pub(super) fn follow(&mut self, _value: &str, _typed: bool) {}

    pub(super) fn install(app: &mut App) {
        install(app);
    }

    /// Only a docked keyboard covers anything.
    pub(super) fn height(&self) -> u32 {
        self.covered
    }

    pub(super) fn open(&mut self, kind: FieldKind, value: &str) {
        self.relay.gives_up();
        self.begin(Some(kind), value, None);
    }

    /// Does what a field that reads keys needs of the editor, once [`sync`] runs.
    pub(super) fn obey(&mut self, order: Order) {
        match order {
            Order::Open(kind, holds) => self.begin(Some(kind), holds.text(), Some(span(&holds))),
            Order::Write { seen, wants } => self.write = Some((seen, wants)),
            Order::Paste => self.paste = true,
            Order::Close => self.close(),
        }
    }

    /// [`sync`] has looked: the editor and the game share a thread.
    #[allow(clippy::unused_self)] // Android's has to be asked
    pub(super) fn look(&mut self) {}

    fn begin(&mut self, kind: Option<FieldKind>, value: &str, caret: Option<(usize, usize)>) {
        self.event = None;
        (self.write, self.paste) = (None, false);
        self.active = true;
        self.closing = false;
        self.request = Some(Request {
            kind,
            text: Zeroizing::new(value.to_owned()),
            caret,
        });
    }

    pub(super) fn close(&mut self) {
        // A focus change can park the caret one update before the new
        // field activates. Drop edits immediately, but allow that update
        // to reuse the responder and its current keyboard geometry.
        if self.active {
            self.closing = true;
        }
        self.active = false;
        self.request = None;
        self.event = None;
        (self.write, self.paste) = (None, false);
    }

    pub(super) fn drain(&mut self) -> Vec<SoftKey> {
        self.event.take().into_iter().collect()
    }
}

fn create(mtm: MainThreadMarker, view: &UIView, lines: bool) -> Pad {
    if lines {
        let area = UITextView::new(mtm);
        area.setAlpha(0.);
        view.addSubview(&area);
        return Pad::Lines(area);
    }
    let field = UITextField::new(mtm);
    field.setAlpha(0.);
    // SAFETY: the target is the control itself and inherits the zero-argument
    // resignFirstResponder action from UIResponder. No Rust callback escapes.
    unsafe {
        field.addTarget_action_forControlEvents(
            Some(&field),
            sel!(resignFirstResponder),
            UIControlEvents::EditingDidEndOnExit,
        );
    }
    view.addSubview(&field);
    Pad::Line(field)
}

// UIKit forwards UITextInputTraits setters dynamically. They are missing
// from UITextField's static method table on iOS 17.5, so objc2's debug
// encoding check rejects the generated bindings. Keep the exception local
// to these typed sends, without disabling checks across Metal and UIKit.
fn set_traits(pad: &Pad, keyboard: UIKeyboardType, secure: bool, prose: bool) {
    type SetEnum = unsafe extern "C-unwind" fn(&UIView, Sel, isize);
    type SetBool = unsafe extern "C-unwind" fn(&UIView, Sel, Bool);
    let field = pad.view();
    // Sentences with a capital, and corrected; anything else as it is typed.
    let (capitals, corrects) = if prose {
        (
            UITextAutocapitalizationType::Sentences,
            UITextAutocorrectionType::Yes,
        )
    } else {
        (
            UITextAutocapitalizationType::None,
            UITextAutocorrectionType::No,
        )
    };
    let returns = match pad {
        Pad::Line(_) => UIReturnKeyType::Done,
        Pad::Lines(_) => UIReturnKeyType::Default,
    };
    // SAFETY: objc_msgSend must be cast to the Objective-C method ABI.
    // UITextField and UITextView, which a `Pad` is one of, implement these
    // five public UITextInputTraits setters, each returning void. The four enums are NSInteger and secureTextEntry
    // uses Objective-C BOOL. The live receiver is main-thread-only.
    unsafe {
        let send: SetEnum = std::mem::transmute(objc2::ffi::objc_msgSend as *const ());
        let flag: SetBool = std::mem::transmute(objc2::ffi::objc_msgSend as *const ());
        send(field, sel!(setAutocapitalizationType:), capitals.0);
        send(field, sel!(setAutocorrectionType:), corrects.0);
        send(field, sel!(setReturnKeyType:), returns.0);
        send(field, sel!(setKeyboardType:), keyboard.0);
        flag(field, sel!(setSecureTextEntry:), Bool::new(secure));
    }
}

fn configure(pad: &Pad, request: &Request, changed: bool) {
    let field = pad.view();
    pad.set_text(None);
    let secure = matches!(
        request.kind,
        Some(FieldKind::Password | FieldKind::NewPassword | FieldKind::Secret)
    );
    let keyboard = match request.kind {
        Some(FieldKind::Url) => UIKeyboardType::URL,
        None => UIKeyboardType::NumbersAndPunctuation,
        _ => UIKeyboardType::Default,
    };
    let prose = matches!(request.kind, Some(FieldKind::Prose | FieldKind::Message));
    let focused = field.isFirstResponder();
    if changed || !focused {
        set_traits(pad, keyboard, secure, prose);
    }
    pad.set_text(Some(&request.text));
    if !focused {
        field.becomeFirstResponder();
    } else if changed {
        field.reloadInputViews();
    }
    let end = usize::MAX;
    let start = if request.kind.is_none() { 0 } else { end };
    pad.select(request.caret.unwrap_or((start, end)));
}

fn sync(
    mut editor: NonSendMut<Editor>,
    mut keys: ResMut<SoftKeyboard>,
    mut edges: ResMut<SafeEdges>,
    windows: Query<&Window>,
) {
    let (Some(mtm), Ok(window)) = (MainThreadMarker::new(), windows.single()) else {
        return;
    };
    // This winit client has a single UIWindow and no scene manifest.
    #[allow(deprecated)]
    let Some(view) = UIApplication::sharedApplication(mtm)
        .keyWindow()
        .and_then(|w| w.rootViewController())
        .and_then(|controller| controller.view())
    else {
        return;
    };
    let scale = f64::from(window.scale_factor());
    let pixels = |n: f64| (n * scale).round() as u32;
    let safe = view.safeAreaInsets();
    edges.set_if_neq(SafeEdges::from_cutout(
        pixels(safe.left),
        pixels(safe.top),
        pixels(safe.right),
        pixels(safe.bottom),
    ));
    if !keys.inner.active {
        if std::mem::take(&mut keys.inner.closing) {
            return;
        }
        keys.inner.covered = 0;
        if let Some(pad) = editor.field.take() {
            pad.view().resignFirstResponder();
            pad.set_text(None);
            pad.view().removeFromSuperview();
            editor.previous = None;
        }
        // UIKit can hand first responder back to winit's UIKeyInput view
        // when the field resigns. That would immediately raise a second
        // keyboard with a Return key, covering the restored form.
        if view.isFirstResponder() {
            view.resignFirstResponder();
        }
        return;
    }
    let inner = &mut keys.inner;
    let Editor {
        field,
        kind,
        previous,
    } = &mut *editor;
    let lines = inner.relay.serves();
    // The other sort takes the keyboard over before the last one goes.
    let old = field.take_if(|pad| matches!(pad, Pad::Lines(_)) != lines);
    let pad = field.get_or_insert_with(|| create(mtm, &view, lines));
    if let Some(request) = inner.request.take() {
        configure(pad, &request, *kind != request.kind || old.is_some());
        *kind = request.kind;
        *previous = None;
    }
    if let Some(old) = old {
        old.set_text(None);
        old.view().removeFromSuperview();
    }
    if !pad.view().isFirstResponder() {
        inner.covered = 0;
        if lines {
            inner.rest();
        } else {
            inner.event = Some(SoftKey::Dismiss);
        }
        return;
    }
    if std::mem::take(&mut inner.paste) {
        // SAFETY: `paste:` is a public action of both, takes any sender and
        // returns nothing.
        let () = unsafe { msg_send![pad.view(), paste: None::<&AnyObject>] };
    }
    let mut wrote = false;
    if let Some((seen, wants)) = inner.write.take()
        && *pad.text() == seen.text()
    {
        if wants.text() != seen.text() {
            pad.set_text(Some(wants.text()));
        }
        pad.select(span(&wants));
        wrote = true;
    }
    let keyboard = view.keyboardLayoutGuide().layoutFrame();
    inner.covered = if keyboard.size.height > safe.bottom + 1. {
        pixels(view.bounds().size.height - keyboard.origin.y)
    } else {
        0
    };
    let text = pad.text();
    let field = pad.input();
    let begin = field.beginningOfDocument();
    let (cursor, anchor) = field
        .selectedTextRange()
        .map_or((text.len(), None), |range| {
            let byte = |pos: &objc2_ui_kit::UITextPosition| {
                baylee_client_core::textbuf::byte_of_utf16(
                    &text,
                    usize::try_from(field.offsetFromPosition_toPosition(&begin, pos))
                        .unwrap_or_default(),
                )
            };
            let start = byte(&range.start());
            let end = byte(&range.end());
            (end, (start != end).then_some(start))
        });
    if lines {
        let mut holds = TextBuffer::new("");
        holds.set(&text, cursor, anchor);
        inner.relay.sees(holds, wrote);
        return;
    }
    if previous.as_ref().is_none_or(|old| old.0 != text) {
        inner.event = Some(SoftKey::Text {
            value: text.to_string(),
            cursor,
            anchor,
        });
    } else if previous
        .as_ref()
        .is_some_and(|old| (old.1, old.2) != (cursor, anchor))
    {
        inner.event = Some(SoftKey::Caret { cursor, anchor });
    }
    *previous = Some((text, cursor, anchor));
}
