//! A real Android editor handles IME composition, selection and paste.
//! Only the UI thread touches the view. Bevy samples it asynchronously,
//! at most once in flight. Changing fields discards the old mailbox.
//!
//! A field that reads keys has an editor of several lines: only then does a soft
//! keyboard offer Enter, which comes as the line break it makes.
use super::relay::{Order, Relay};
use super::strokes::span;
use super::{FieldKind, SoftKey, SoftKeyboard};
use crate::hud::scale::android::on_ui;
use baylee_client_core::textbuf::TextBuffer;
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
/// A field that reads keys has heard these itself, and what it made of them is
/// written into the editor.
///
/// Enter comes this way too, from a real keyboard and as the soft keyboard's
/// action key ([`ACTION`]), and submits what the field holds.
fn forward_keypad(
    mut keys: bevy::prelude::ResMut<SoftKeyboard>,
    mut events: bevy::prelude::MessageReader<bevy::input::keyboard::KeyboardInput>,
) {
    use bevy::prelude::{DetectChangesMut as _, KeyCode};
    let inner = &mut keys.bypass_change_detection().inner;
    if inner.relay.serves() {
        for event in events.read().filter(|e| e.state.is_pressed()) {
            if matches!(event.key_code, KeyCode::Enter | KeyCode::Tab) {
                inner.relay.fields.leads_on();
            }
        }
        return;
    }
    let Some(session) = inner.session.as_ref() else {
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
            KeyCode::ArrowLeft => 21,
            KeyCode::ArrowRight => 22,
            KeyCode::Home => 122,
            KeyCode::End => 123,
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
    pub(super) relay: Relay,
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
    /// What the editor is to hold instead of what it was last seen with.
    write: Option<(TextBuffer, TextBuffer)>,
    /// What the lobby's field held a frame ago.
    held: Option<Zeroizing<String>>,
}

struct Sample {
    /// Something was written into the editor just before.
    wrote: bool,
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
            self.keys.inner.relay.gives_up();
            self.keys.inner.start(input, value, None);
        }
    }
}

impl Inner {
    /// [`forward_keypad`] writes them into the editor.
    #[allow(clippy::unused_self)] // no other platform has one to ask
    pub(super) fn takes_real_keys(&self) -> bool {
        true
    }

    pub(super) fn install(app: &mut bevy::prelude::App) {
        app.add_systems(bevy::prelude::Update, forward_keypad);
        super::app::install(app);
    }

    pub(super) fn height(&self) -> u32 {
        self.session.as_ref().map_or(0, |s| s.height)
    }

    pub(super) fn open(&mut self, kind: FieldKind, value: &str) {
        self.relay.gives_up();
        self.start(Self::input(kind), value, None);
    }

    /// Does what a field that reads keys needs of the editor.
    pub(super) fn obey(&mut self, order: Order) {
        /// `TYPE_TEXT_FLAG_MULTI_LINE`.
        const LINES: i32 = 0x20000;
        match order {
            Order::Open(kind, holds) => {
                self.start(Self::input(kind) | LINES, holds.text(), Some(span(&holds)));
            }
            Order::Write { seen, wants } => {
                if let Some(session) = self.session.as_mut() {
                    session.write = Some((seen, wants));
                }
            }
            Order::Paste => {
                if let Some(session) = self.session.as_ref() {
                    let editor = session.editor.clone();
                    on_ui(move |env, _| {
                        let editor = editor.lock().unwrap();
                        let Some(view) = &editor.view else {
                            return Ok(());
                        };
                        // `android.R.id.paste`
                        env.call_method(
                            view.as_obj(),
                            jni_str!("onTextContextMenuItem"),
                            jni_sig!("(I)Z"),
                            &[JValue::Int(0x0102_0022)],
                        )
                        .map(drop)
                    });
                }
            }
            Order::Close => self.close(),
        }
    }

    fn input(kind: FieldKind) -> i32 {
        match kind {
            FieldKind::Password | FieldKind::NewPassword | FieldKind::Secret => 0x81,
            FieldKind::Url => 0x11,
            FieldKind::Name | FieldKind::Username => 0x80001, // no autocorrect
            // Sentences with a capital, and corrected.
            FieldKind::Prose | FieldKind::Message => 0xC001,
        }
    }

    /// `caret`: where the selection began and ends, or else behind the text.
    fn start(&mut self, input: i32, value: &str, caret: Option<(usize, usize)>) {
        let previous = self.session.take();
        let text = Zeroizing::new(value.to_owned());
        let editor = Arc::new(Mutex::new(Editor::default()));
        self.session = Some(Session {
            editor: editor.clone(),
            pending: false,
            last: None,
            height: previous.as_ref().map_or(0, |s| s.height),
            write: None,
            held: None,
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
            let result = configure(env, activity, view.as_obj(), input, (&text, caret), reused);
            editor.lock().unwrap().view = Some(view);
            result
        });
    }

    /// Writes into the editor what the client put into the field by itself. What
    /// it made of something typed stays the field's own.
    pub(super) fn follow(&mut self, value: &str, typed: bool) {
        let Some(session) = self.session.as_mut().filter(|_| !self.relay.serves()) else {
            return;
        };
        if session.held.as_ref().is_some_and(|held| **held == value) {
            return;
        }
        let first = session
            .held
            .replace(Zeroizing::new(value.to_owned()))
            .is_none();
        if let Some(seen) = session.last.as_ref().filter(|_| !typed && !first) {
            session.write = Some((TextBuffer::new(&seen.text), TextBuffer::new(value)));
        }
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

    /// Passes on what a field that reads keys was typed.
    pub(super) fn look(&mut self) {
        if !self.relay.serves() {
            return;
        }
        let Some(session) = self.session.as_mut() else {
            return;
        };
        let sample = (session.editor.try_lock().ok()).and_then(|mut editor| editor.sample.take());
        if let Some(sample) = sample {
            session.pending = false;
            let gone = session.height > 0 && sample.height == 0;
            session.height = sample.height;
            let mut holds = TextBuffer::new("");
            holds.set(&sample.text, sample.cursor, sample.anchor);
            self.relay.sees(holds, sample.wrote);
            if gone {
                // Back. The caret stays where it is, for a tap or a real keyboard.
                self.rest();
                return;
            }
        }
        session.ask();
    }

    pub(super) fn drain(&mut self) -> Vec<SoftKey> {
        let Some(session) = self.session.as_mut().filter(|_| !self.relay.serves()) else {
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
        if !matches!(keys.last(), Some(SoftKey::Dismiss)) {
            session.ask();
        }
        keys
    }
}

impl Session {
    /// Has the UI thread look at the editor, unless it is about to; and write
    /// into it before that, if nothing was typed since it was last seen.
    fn ask(&mut self) {
        if self.pending {
            return;
        }
        self.pending = true;
        let (editor, write) = (self.editor.clone(), self.write.take());
        on_ui(move |env, _| {
            let mut editor = editor.lock().unwrap();
            if let Some(view) = editor.view.as_ref() {
                let view = view.as_obj();
                let mut sample = read(env, view)?;
                if let Some((seen, wants)) = write
                    && *sample.text == seen.text()
                {
                    if wants.text() != seen.text() {
                        set_text(env, view, wants.text())?;
                    }
                    select(env, view, span(&wants))?;
                    sample = read(env, view)?;
                    sample.wrote = true;
                }
                editor.sample = Some(sample);
            }
            Ok(())
        });
    }
}

fn set_text(env: &mut Env<'_>, view: &JObject<'_>, text: &str) -> Result<()> {
    let text = JString::new(env, text)?;
    env.call_method(
        view,
        jni_str!("setText"),
        jni_sig!("(Ljava/lang/CharSequence;)V"),
        &[JValue::Object(&text)],
    )?;
    Ok(())
}

/// Selects what lies between where it began and the caret, in UTF-16 units.
fn select(env: &mut Env<'_>, view: &JObject<'_>, (from, caret): (usize, usize)) -> Result<()> {
    // An index past the end is an exception: a filter may have shortened it.
    let length = env
        .call_method(view, jni_str!("length"), jni_sig!("()I"), &[])?
        .i()?;
    let [from, caret] = [from, caret].map(|at| i32::try_from(at).unwrap_or(length).min(length));
    env.call_method(
        view,
        jni_str!("setSelection"),
        jni_sig!("(II)V"),
        &[JValue::Int(from), JValue::Int(caret)],
    )?;
    Ok(())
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
    (value, caret): (&str, Option<(usize, usize)>),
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
    // The view is a point wide, and a long text would be broken at every letter.
    env.call_method(
        view,
        jni_str!("setHorizontallyScrolling"),
        jni_sig!("(Z)V"),
        &[JValue::Bool(true)],
    )?;
    set_text(env, view, value)?;
    if matches!(input, 2 | 0x24) {
        env.call_method(view, jni_str!("selectAll"), jni_sig!("()V"), &[])?;
    } else {
        select(env, view, caret.unwrap_or((usize::MAX, usize::MAX)))?;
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
        wrote: false,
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
