//! UIKit owns composition and the selection. Only the main-thread system
//! touches its objects. The regular Bevy resource contains plain text.
use super::{FieldKind, SoftKey, SoftKeyboard};
use crate::hud::scale::{SafeEdges, follow_the_window};
use bevy::prelude::*;
use objc2::runtime::{Bool, Sel};
use objc2::{MainThreadMarker, rc::Retained, sel};
use objc2_foundation::NSString;
use objc2_ui_kit::{
    UIApplication, UIControlEvents, UIKeyboardType, UIReturnKeyType, UITextAutocapitalizationType,
    UITextAutocorrectionType, UITextField, UITextInput, UIView,
};
use zeroize::Zeroizing;

fn install(app: &mut App) {
    app.init_resource::<SafeEdges>()
        .insert_non_send(Editor::default())
        .add_systems(PreUpdate, sync.before(follow_the_window));
}

#[derive(Default)]
pub(super) struct Inner {
    active: bool,
    closing: bool,
    request: Option<Request>,
    covered: u32,
    event: Option<SoftKey>,
}

struct Request {
    kind: Option<FieldKind>,
    text: Zeroizing<String>,
}

#[derive(Default)]
struct Editor {
    field: Option<Retained<UITextField>>,
    kind: Option<FieldKind>,
    previous: Option<(Zeroizing<String>, usize, Option<usize>)>,
}

impl super::Hold<'_> {
    /// The punctuation layout includes digits, a colon and a Done key.
    pub fn open_number(&mut self, value: &str, _time: bool) {
        if self.may_open() {
            self.keys.inner.begin(None, value);
        }
    }
}

impl Inner {
    /// Only a docked keyboard covers anything.
    pub(super) fn covered(&self) -> u32 {
        self.covered
    }

    pub(super) fn install(app: &mut App) {
        install(app);
    }

    // A field that reads keys is not served here yet: `SoftKeyboard::serve` says
    // which it is, and `browser_actions::strokes` would turn this editor's text
    // into its keys as it does a page's. The chat takes the text whole instead.
    pub(super) const SERVES_KEYS: bool = false;

    pub(super) fn yields(&mut self) {
        self.close();
    }
    pub(super) fn reopens(&mut self) -> bool {
        false
    }
    pub(super) fn wants_fields(&mut self) -> bool {
        false
    }
    pub(super) fn fields_are(
        &mut self,
        _fields: Vec<bevy::prelude::Rect>,
        _caret: Option<bevy::prelude::Rect>,
    ) {
    }
    pub(super) fn tapped_beside(&mut self) -> Option<bevy::prelude::Vec2> {
        None
    }
    pub(super) fn rest(&mut self) {}

    pub(super) fn open(&mut self, kind: FieldKind, value: &str) {
        self.begin(Some(kind), value);
    }

    fn begin(&mut self, kind: Option<FieldKind>, value: &str) {
        self.event = None;
        self.active = true;
        self.closing = false;
        self.request = Some(Request {
            kind,
            text: Zeroizing::new(value.to_owned()),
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
    }

    pub(super) fn drain(&mut self) -> Vec<SoftKey> {
        self.event.take().into_iter().collect()
    }
}

fn create(mtm: MainThreadMarker, view: &UIView) -> Retained<UITextField> {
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
    field
}

// UIKit forwards UITextInputTraits setters dynamically. They are missing
// from UITextField's static method table on iOS 17.5, so objc2's debug
// encoding check rejects the generated bindings. Keep the exception local
// to these typed sends, without disabling checks across Metal and UIKit.
fn set_traits(field: &UITextField, keyboard: UIKeyboardType, secure: bool) {
    type SetEnum = unsafe extern "C-unwind" fn(&UITextField, Sel, isize);
    type SetBool = unsafe extern "C-unwind" fn(&UITextField, Sel, Bool);
    // SAFETY: objc_msgSend must be cast to the Objective-C method ABI.
    // UITextField implements these five public UITextInputTraits setters,
    // each returning void. The four enums are NSInteger and secureTextEntry
    // uses Objective-C BOOL. The live receiver is main-thread-only.
    unsafe {
        let send: SetEnum = std::mem::transmute(objc2::ffi::objc_msgSend as *const ());
        let flag: SetBool = std::mem::transmute(objc2::ffi::objc_msgSend as *const ());
        send(
            field,
            sel!(setAutocapitalizationType:),
            UITextAutocapitalizationType::None.0,
        );
        send(
            field,
            sel!(setAutocorrectionType:),
            UITextAutocorrectionType::No.0,
        );
        send(field, sel!(setReturnKeyType:), UIReturnKeyType::Done.0);
        send(field, sel!(setKeyboardType:), keyboard.0);
        flag(field, sel!(setSecureTextEntry:), Bool::new(secure));
    }
}

fn configure(field: &UITextField, request: &Request, changed: bool) {
    field.setText(None);
    let secure = matches!(
        request.kind,
        Some(FieldKind::Password | FieldKind::NewPassword | FieldKind::Secret)
    );
    let keyboard = match request.kind {
        Some(FieldKind::Url) => UIKeyboardType::URL,
        None => UIKeyboardType::NumbersAndPunctuation,
        _ => UIKeyboardType::Default,
    };
    let focused = field.isFirstResponder();
    if changed || !focused {
        set_traits(field, keyboard, secure);
    }
    field.setText(Some(&NSString::from_str(&request.text)));
    if !focused {
        field.becomeFirstResponder();
    } else if changed {
        field.reloadInputViews();
    }
    let end = field.endOfDocument();
    let start = if request.kind.is_none() {
        field.beginningOfDocument()
    } else {
        end.clone()
    };
    let range = field.textRangeFromPosition_toPosition(&start, &end);
    field.setSelectedTextRange(range.as_deref());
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
        if let Some(field) = editor.field.take() {
            field.resignFirstResponder();
            field.setText(None);
            field.removeFromSuperview();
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
    let field = field.get_or_insert_with(|| create(mtm, &view));
    if let Some(request) = inner.request.take() {
        configure(field, &request, *kind != request.kind);
        *kind = request.kind;
        *previous = None;
    }
    if !field.isFirstResponder() {
        inner.event = Some(SoftKey::Dismiss);
        inner.covered = 0;
        return;
    }
    let keyboard = view.keyboardLayoutGuide().layoutFrame();
    inner.covered = if keyboard.size.height > safe.bottom + 1. {
        pixels(view.bounds().size.height - keyboard.origin.y)
    } else {
        0
    };
    let text = Zeroizing::new(field.text().map(|t| t.to_string()).unwrap_or_default());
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
