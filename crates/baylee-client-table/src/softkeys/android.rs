//! A real Android editor handles IME composition, selection and paste.
//! Only the UI thread touches the view. Bevy samples it asynchronously,
//! at most once in flight. Changing fields discards the old mailbox.
use super::{FieldKind, SoftKey, SoftKeyboard};
use crate::hud::scale::android::on_ui;
use bevy::android::android_activity::AndroidApp;
use jni::{
    Env,
    errors::Result,
    jni_sig, jni_str,
    objects::{JObject, JString, JValue},
    refs::Global,
};
use std::sync::{Arc, Mutex};
use zeroize::Zeroizing;

/// Keys can arrive as Android KeyEvents rather than as committed text:
/// numbers and deletes from some soft keyboards, and in a password field
/// every letter of a real keyboard, which the soft one passes on there.
/// NativeActivity routes those to the game queue. Hand just those back to
/// the editor so its selection and IME stay in sync. What the soft keyboard
/// did take never comes here, so nothing is typed twice.
///
/// Enter comes this way too, from a real keyboard and as the soft keyboard's
/// action key ([`ACTION`]), and submits what the field holds.
fn forward_keypad(
    keys: bevy::prelude::Res<SoftKeyboard>,
    mut events: bevy::prelude::MessageReader<bevy::input::keyboard::KeyboardInput>,
) {
    use bevy::prelude::KeyCode;
    let Some(session) = keys.inner.session.as_ref() else {
        events.clear();
        return;
    };
    for event in events.read().filter(|e| e.state.is_pressed()) {
        if matches!(event.key_code, KeyCode::Enter | KeyCode::NumpadEnter) {
            if !event.repeat {
                submit(session.editor.clone());
            }
            continue;
        }
        let code = match event.key_code {
            KeyCode::Digit0 | KeyCode::Numpad0 => 7,
            KeyCode::Digit1 | KeyCode::Numpad1 => 8,
            KeyCode::Digit2 | KeyCode::Numpad2 => 9,
            KeyCode::Digit3 | KeyCode::Numpad3 => 10,
            KeyCode::Digit4 | KeyCode::Numpad4 => 11,
            KeyCode::Digit5 | KeyCode::Numpad5 => 12,
            KeyCode::Digit6 | KeyCode::Numpad6 => 13,
            KeyCode::Digit7 | KeyCode::Numpad7 => 14,
            KeyCode::Digit8 | KeyCode::Numpad8 => 15,
            KeyCode::Digit9 | KeyCode::Numpad9 => 16,
            KeyCode::Backspace => 67,
            KeyCode::Delete => 112,
            _ => 0,
        };
        // A digit's key with Shift held is another sign.
        let typed = event
            .text
            .as_ref()
            .filter(|text| !text.chars().all(|c| c.is_ascii_digit() || c.is_control()))
            .map(|text| Zeroizing::new(text.to_string()));
        if code == 0 && typed.is_none() {
            continue;
        }
        let editor = session.editor.clone();
        on_ui(move |env, _| {
            let editor = editor.lock().unwrap();
            let Some(view) = &editor.view else {
                return Ok(());
            };
            match typed {
                Some(text) => insert(env, view.as_obj(), &text),
                None => press(env, view.as_obj(), code),
            }
        });
    }
}

/// Reads the field once more, after all that was typed before, and has it
/// submitted with that.
fn submit(editor: Arc<Mutex<Editor>>) {
    on_ui(move |env, _| {
        let mut editor = editor.lock().unwrap();
        if let Some(view) = editor.view.as_ref() {
            editor.sample = Some(read(env, view.as_obj())?);
            editor.submitted = true;
        }
        Ok(())
    });
}

/// Presses and lets go of one key in the editor.
fn press(env: &mut Env<'_>, view: &JObject<'_>, code: i32) -> Result<()> {
    for action in [0, 1] {
        let key = env.new_object(
            jni_str!("android/view/KeyEvent"),
            jni_sig!("(II)V"),
            &[JValue::Int(action), JValue::Int(code)],
        )?;
        env.call_method(
            view,
            jni_str!("dispatchKeyEvent"),
            jni_sig!("(Landroid/view/KeyEvent;)Z"),
            &[JValue::Object(&key)],
        )?;
    }
    Ok(())
}

/// Puts `text` where the caret is, in place of what is selected.
fn insert(env: &mut Env<'_>, view: &JObject<'_>, text: &str) -> Result<()> {
    let mut ends = [0; 2];
    for (end, method) in ends
        .iter_mut()
        .zip([jni_str!("getSelectionStart"), jni_str!("getSelectionEnd")])
    {
        *end = env
            .call_method(view, method, jni_sig!("()I"), &[])?
            .i()?
            .max(0);
    }
    let field = env
        .call_method(
            view,
            jni_str!("getEditableText"),
            jni_sig!("()Landroid/text/Editable;"),
            &[],
        )?
        .l()?;
    if field.is_null() {
        return Ok(());
    }
    let text = JString::new(env, text)?;
    env.call_method(
        &field,
        jni_str!("replace"),
        jni_sig!("(IILjava/lang/CharSequence;)Landroid/text/Editable;"),
        &[
            JValue::Int(ends[0].min(ends[1])),
            JValue::Int(ends[0].max(ends[1])),
            JValue::Object(&text),
        ],
    )?;
    Ok(())
}

#[derive(Default)]
pub(super) struct Inner {
    session: Option<Session>,
}

#[derive(Default)]
struct Editor {
    view: Option<Global<JObject<'static>>>,
    sample: Option<Sample>,
    /// The sample is to be submitted.
    submitted: bool,
}

struct Session {
    editor: Arc<Mutex<Editor>>,
    pending: bool,
    last: Option<Sample>,
    height: u32,
}

struct Sample {
    text: Zeroizing<String>,
    cursor: usize,
    anchor: Option<usize>,
    height: u32,
}

impl super::Hold<'_> {
    /// Integer keypad for life and mulligans, time keypad with a colon for clocks.
    pub fn open_number(&mut self, value: &str, time: bool) {
        if self.may_open() {
            let input = if time { 0x24 } else { 2 };
            self.keys.inner.start(input, value);
        }
    }
}

impl Inner {
    pub(super) fn covered(&self) -> u32 {
        self.session.as_ref().map_or(0, |s| s.height)
    }

    pub(super) fn install(app: &mut bevy::prelude::App) {
        app.add_systems(bevy::prelude::Update, forward_keypad);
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
        let input = match kind {
            FieldKind::Password | FieldKind::NewPassword | FieldKind::Secret => 0x81,
            FieldKind::Url => 0x11,
            FieldKind::Name | FieldKind::Username => 0x80001, // no autocorrect
            // Sentences with a capital, and corrected.
            FieldKind::Prose | FieldKind::Message => 0xC001,
        };
        self.start(input, value);
    }

    fn start(&mut self, input: i32, value: &str) {
        let previous = self.session.take();
        let text = Zeroizing::new(value.to_owned());
        let editor = Arc::new(Mutex::new(Editor::default()));
        self.session = Some(Session {
            editor: editor.clone(),
            pending: false,
            last: None,
            height: previous.as_ref().map_or(0, |s| s.height),
        });
        on_ui(move |env, activity| {
            // Preserve the input connection while switching fields. Detaching
            // the focused view also cancels a pending show animation.
            let old = previous.and_then(|s| s.editor.lock().unwrap().view.take());
            let reused = old.is_some();
            let view = match old {
                Some(view) => view,
                None => create(env, activity)?,
            };
            let result = configure(env, activity, view.as_obj(), input, &text, reused);
            editor.lock().unwrap().view = Some(view);
            result
        });
    }

    pub(super) fn close(&mut self) {
        let Some(session) = self.session.take() else {
            return;
        };
        on_ui(move |env, activity| {
            let Some(view) = session.editor.lock().unwrap().view.take() else {
                return Ok(());
            };
            let view = view.as_obj();
            {
                let manager = keyboard(env, activity)?;
                let token = env
                    .call_method(
                        view,
                        jni_str!("getWindowToken"),
                        jni_sig!("()Landroid/os/IBinder;"),
                        &[],
                    )?
                    .l()?;
                env.call_method(
                    &manager,
                    jni_str!("hideSoftInputFromWindow"),
                    jni_sig!("(Landroid/os/IBinder;I)Z"),
                    &[JValue::Object(&token), JValue::Int(0)],
                )?;
            }
            env.call_method(
                view,
                jni_str!("setText"),
                jni_sig!("(Ljava/lang/CharSequence;)V"),
                &[JValue::Object(&JObject::null())],
            )?;
            let parent = env
                .call_method(
                    view,
                    jni_str!("getParent"),
                    jni_sig!("()Landroid/view/ViewParent;"),
                    &[],
                )?
                .l()?;
            if !parent.is_null() {
                env.call_method(
                    &parent,
                    jni_str!("removeView"),
                    jni_sig!("(Landroid/view/View;)V"),
                    &[JValue::Object(view)],
                )?;
            }
            Ok(())
        });
    }

    pub(super) fn drain(&mut self) -> Vec<SoftKey> {
        let Some(session) = self.session.as_mut() else {
            return vec![];
        };
        let mut keys = Vec::new();
        if let Ok(mut editor) = session.editor.try_lock()
            && let Some(sample) = editor.sample.take()
        {
            session.pending = false;
            let submitted = std::mem::take(&mut editor.submitted);
            let old = session.last.as_ref();
            let Sample { cursor, anchor, .. } = sample;
            if old.is_none_or(|prev| prev.text != sample.text) {
                keys.push(SoftKey::Text {
                    value: sample.text.to_string(),
                    cursor,
                    anchor,
                });
            } else if old.is_some_and(|prev| (prev.cursor, prev.anchor) != (cursor, anchor)) {
                keys.push(SoftKey::Caret { cursor, anchor });
            }
            if submitted {
                keys.push(SoftKey::Submit);
            }
            if session.height > 0 && sample.height == 0 {
                keys.push(SoftKey::Dismiss);
            }
            session.height = sample.height;
            session.last = Some(sample);
        }
        if !session.pending && !matches!(keys.last(), Some(SoftKey::Dismiss)) {
            let editor = session.editor.clone();
            session.pending = true;
            on_ui(move |env, _| {
                let mut editor = editor.lock().unwrap();
                if let Some(view) = editor.view.as_ref() {
                    editor.sample = Some(read(env, view.as_obj())?);
                }
                Ok(())
            });
        }
        keys
    }
}

fn keyboard<'a>(env: &mut Env<'a>, activity: &JObject<'_>) -> Result<JObject<'a>> {
    let service = JString::new(env, "input_method")?;
    env.call_method(
        activity,
        jni_str!("getSystemService"),
        jni_sig!("(Ljava/lang/String;)Ljava/lang/Object;"),
        &[JValue::Object(&service)],
    )?
    .l()
}

/// The editor's options: GO, `NO_FULLSCREEN`, `NO_EXTRACT_UI` and
/// `NO_PERSONALIZED_LEARNING`. An `EditText` answers the action DONE by closing
/// the keyboard and tells nobody but a Java listener, which this client has
/// not. For GO it sends the window an Enter key, and that reaches us.
const ACTION: i32 = 0x1300_0002;

fn create<'a>(env: &mut Env<'a>, activity: &JObject<'_>) -> Result<Global<JObject<'static>>> {
    let view = env.new_object(
        jni_str!("android/widget/EditText"),
        jni_sig!("(Landroid/content/Context;)V"),
        &[JValue::Object(activity)],
    )?;
    env.call_method(
        &view,
        jni_str!("setSingleLine"),
        jni_sig!("(Z)V"),
        &[JValue::Bool(true)],
    )?;

    env.call_method(
        &view,
        jni_str!("setImeOptions"),
        jni_sig!("(I)V"),
        &[JValue::Int(ACTION)],
    )?;
    env.call_method(
        &view,
        jni_str!("setImportantForAutofill"),
        jni_sig!("(I)V"),
        &[JValue::Int(2)],
    )?;
    env.call_method(
        &view,
        jni_str!("setAlpha"),
        jni_sig!("(F)V"),
        &[JValue::Float(0.)],
    )?;
    let params = env.new_object(
        jni_str!("android/view/ViewGroup$LayoutParams"),
        jni_sig!("(II)V"),
        &[JValue::Int(1), JValue::Int(1)],
    )?;
    env.call_method(
        activity,
        jni_str!("addContentView"),
        jni_sig!("(Landroid/view/View;Landroid/view/ViewGroup$LayoutParams;)V"),
        &[JValue::Object(&view), JValue::Object(&params)],
    )?;
    env.new_global_ref(&view)
}

fn configure(
    env: &mut Env<'_>,
    activity: &JObject<'_>,
    view: &JObject<'_>,
    input: i32,
    value: &str,
    reused: bool,
) -> Result<()> {
    if reused {
        env.call_method(
            view,
            jni_str!("setText"),
            jni_sig!("(Ljava/lang/CharSequence;)V"),
            &[JValue::Object(&JObject::null())],
        )?;
    }
    env.call_method(
        view,
        jni_str!("setInputType"),
        jni_sig!("(I)V"),
        &[JValue::Int(input)],
    )?;
    let text = JString::new(env, value)?;
    env.call_method(
        view,
        jni_str!("setText"),
        jni_sig!("(Ljava/lang/CharSequence;)V"),
        &[JValue::Object(&text)],
    )?;
    if matches!(input, 2 | 0x24) {
        env.call_method(view, jni_str!("selectAll"), jni_sig!("()V"), &[])?;
    } else {
        let length = env
            .call_method(view, jni_str!("length"), jni_sig!("()I"), &[])?
            .i()?;
        env.call_method(
            view,
            jni_str!("setSelection"),
            jni_sig!("(I)V"),
            &[JValue::Int(length)],
        )?;
    }
    env.call_method(view, jni_str!("requestFocus"), jni_sig!("()Z"), &[])?
        .z()?;
    let manager = keyboard(env, activity)?;
    if reused {
        env.call_method(
            &manager,
            jni_str!("restartInput"),
            jni_sig!("(Landroid/view/View;)V"),
            &[JValue::Object(view)],
        )?;
    }
    env.call_method(
        &manager,
        jni_str!("showSoftInput"),
        jni_sig!("(Landroid/view/View;I)Z"),
        &[JValue::Object(view), JValue::Int(0)],
    )?;
    Ok(())
}

fn read(env: &mut Env<'_>, view: &JObject<'_>) -> Result<Sample> {
    let editable = env
        .call_method(
            view,
            jni_str!("getText"),
            jni_sig!("()Landroid/text/Editable;"),
            &[],
        )?
        .l()?;
    let object = env
        .call_method(
            editable,
            jni_str!("toString"),
            jni_sig!("()Ljava/lang/String;"),
            &[],
        )?
        .l()?;
    let text = Zeroizing::new(env.cast_local::<JString>(object)?.try_to_string(env)?);
    let at = |n| {
        baylee_client_core::textbuf::byte_of_utf16(&text, usize::try_from(n).unwrap_or_default())
    };
    let start = at(env
        .call_method(view, jni_str!("getSelectionStart"), jni_sig!("()I"), &[])?
        .i()?);
    let cursor = at(env
        .call_method(view, jni_str!("getSelectionEnd"), jni_sig!("()I"), &[])?
        .i()?);
    let height = covered(env, view)?;
    Ok(Sample {
        text,
        cursor,
        anchor: (cursor != start).then_some(start),
        height,
    })
}

fn covered(env: &mut Env<'_>, view: &JObject<'_>) -> Result<u32> {
    let insets = env
        .call_method(
            view,
            jni_str!("getRootWindowInsets"),
            jni_sig!("()Landroid/view/WindowInsets;"),
            &[],
        )?
        .l()?;
    if insets.is_null() {
        return Ok(0);
    }
    let bottom = if AndroidApp::sdk_version() >= 30 {
        let ime = env
            .call_static_method(
                jni_str!("android/view/WindowInsets$Type"),
                jni_str!("ime"),
                jni_sig!("()I"),
                &[],
            )?
            .i()?;
        let area = env
            .call_method(
                insets,
                jni_str!("getInsets"),
                jni_sig!("(I)Landroid/graphics/Insets;"),
                &[JValue::Int(ime)],
            )?
            .l()?;
        env.get_field(area, jni_str!("bottom"), jni_sig!("I"))?
            .i()?
    } else {
        env.call_method(
            insets,
            jni_str!("getSystemWindowInsetBottom"),
            jni_sig!("()I"),
            &[],
        )?
        .i()?
    };
    Ok(u32::try_from(bottom).unwrap_or_default())
}
