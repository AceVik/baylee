//! Android's own document picker (`ACTION_OPEN_DOCUMENT`). The client asks
//! for no permission: the player chooses one document, and Android lets the
//! client read that one.
//!
//! The answer comes to the activity on Android's thread ([`picked`]), often
//! before the game draws again. It names the document by an address of the
//! app that keeps it, which may still have to fetch it. So a thread of its
//! own opens and reads it, and [`run`] finds the bytes in [`OPEN`].

use super::{Answer, Kind, bounded};
use crate::hud::scale::android::on_ui;
use crate::lobby::LobbyState;
use bevy::prelude::*;
use jni::{
    Env, JavaVM,
    errors::Result,
    jni_sig, jni_str,
    objects::{JObject, JString, JValue},
    refs::Global,
};
use std::fs::File;
use std::os::fd::FromRawFd as _;
use std::sync::{Mutex, PoisonError};

pub(super) const AVAILABLE: bool = true;

/// `Activity.RESULT_OK`.
const CHOSEN: i32 = -1;

/// The one question there is, and what became of it.
static OPEN: Mutex<Open> = Mutex::new(Open {
    asked: 0,
    now: Now::Nothing,
});

struct Open {
    /// The number of the last question. Android hands it back with the
    /// answer, so one to an older question is told from this one's.
    asked: i32,
    now: Now,
}

enum Now {
    /// Nothing was asked, or the answer was taken.
    Nothing,
    /// The picker is on the screen.
    Choosing(Kind),
    /// The document is being read, which can take as long as a download.
    Reading(Kind),
    /// The answer waits for a frame.
    Answered(Kind, Answer),
}

fn open() -> std::sync::MutexGuard<'static, Open> {
    OPEN.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Answers question `asked`, unless a newer one took its place.
fn answer(asked: i32, answer: Answer) {
    let mut open = open();
    if open.asked == asked
        && let Now::Choosing(kind) | Now::Reading(kind) = open.now
    {
        open.now = Now::Answered(kind, answer);
    }
}

pub(super) fn install(app: &mut App) {
    app.add_systems(Update, run);
}

fn run(state: Option<ResMut<LobbyState>>) {
    let Some(mut state) = state else {
        return;
    };
    if state.files.ask.is_some()
        && let Some((kind, _)) = state.bypass_change_detection().files.ask.take()
    {
        ask(kind);
    }
    let mut open = open();
    if let Now::Answered(..) = open.now
        && let Now::Answered(kind, answer) = std::mem::replace(&mut open.now, Now::Nothing)
    {
        state.files.answer = Some((kind, answer));
    }
}

/// Shows the picker, unless it is on the screen already. A document still
/// being read gives way: its app may never deliver it.
fn ask(kind: Kind) {
    let asked = {
        let mut open = open();
        if matches!(open.now, Now::Choosing(_)) {
            return;
        }
        // A request code is a small number to some Android versions.
        open.asked = open.asked % 0x7fff + 1;
        open.now = Now::Choosing(kind);
        open.asked
    };
    on_ui(move |env, activity| {
        let shown = show(env, activity, kind, asked);
        if shown.is_err() {
            answer(asked, Answer::NoDialog);
        }
        shown
    });
}

/// The types the picker lets through: a picture's, and for a deck every
/// one, because Android knows none for most of a deck list's endings.
const fn types(kind: Kind) -> (&'static str, &'static [&'static str]) {
    match kind {
        Kind::Picture => ("image/*", &["image/png", "image/jpeg", "image/webp"]),
        Kind::Deck => ("*/*", &[]),
    }
}

fn show(env: &mut Env<'_>, activity: &JObject<'_>, kind: Kind, asked: i32) -> Result<()> {
    let action = env.new_string("android.intent.action.OPEN_DOCUMENT")?;
    let intent = env.new_object(
        jni_str!("android/content/Intent"),
        jni_sig!("(Ljava/lang/String;)V"),
        &[JValue::Object(&action)],
    )?;
    // A document that can be opened as a file, not one an app only shows.
    let openable = env.new_string("android.intent.category.OPENABLE")?;
    env.call_method(
        &intent,
        jni_str!("addCategory"),
        jni_sig!("(Ljava/lang/String;)Landroid/content/Intent;"),
        &[JValue::Object(&openable)],
    )?;
    let (all, some) = types(kind);
    let all = env.new_string(all)?;
    env.call_method(
        &intent,
        jni_str!("setType"),
        jni_sig!("(Ljava/lang/String;)Landroid/content/Intent;"),
        &[JValue::Object(&all)],
    )?;
    if !some.is_empty() {
        let list = env.new_object_type_array::<JString>(some.len(), JString::null())?;
        for (at, name) in some.iter().enumerate() {
            let name = env.new_string(name)?;
            list.set_element(env, at, name)?;
        }
        let key = env.new_string("android.intent.extra.MIME_TYPES")?;
        env.call_method(
            &intent,
            jni_str!("putExtra"),
            jni_sig!("(Ljava/lang/String;[Ljava/lang/String;)Landroid/content/Intent;"),
            &[JValue::Object(&key), JValue::Object(&list)],
        )?;
    }
    env.call_method(
        activity,
        jni_str!("startActivityForResult"),
        jni_sig!("(Landroid/content/Intent;I)V"),
        &[JValue::Object(&intent), JValue::Int(asked)],
    )?;
    Ok(())
}

/// The activity was answered. An answer to a question nobody has open is
/// one to a client Android ended meanwhile, and is dropped.
pub(crate) fn picked(
    env: &mut Env<'_>,
    activity: &JObject<'_>,
    asked: i32,
    result: i32,
    intent: &JObject<'_>,
) -> Result<()> {
    {
        let mut open = open();
        let Now::Choosing(kind) = open.now else {
            return Ok(());
        };
        if open.asked != asked {
            return Ok(());
        }
        open.now = Now::Reading(kind);
    }
    if result != CHOSEN || intent.is_null() {
        answer(asked, Answer::Nothing);
        return Ok(());
    }
    let read = fetch(env, activity, asked, intent);
    if read.is_err() {
        answer(asked, Answer::Unreadable);
    }
    read
}

/// Reads the document on a thread of its own.
fn fetch(
    env: &mut Env<'_>,
    activity: &JObject<'_>,
    asked: i32,
    intent: &JObject<'_>,
) -> Result<()> {
    let address = env
        .call_method(
            intent,
            jni_str!("getData"),
            jni_sig!("()Landroid/net/Uri;"),
            &[],
        )?
        .l()?;
    if address.is_null() || !is_content(env, &address)? {
        answer(asked, Answer::Unreadable);
        return Ok(());
    }
    let documents = env
        .call_method(
            activity,
            jni_str!("getContentResolver"),
            jni_sig!("()Landroid/content/ContentResolver;"),
            &[],
        )?
        .l()?;
    let address = env.new_global_ref(&address)?;
    let documents = env.new_global_ref(&documents)?;
    let most = match open().now {
        Now::Reading(kind) => kind.most(),
        _ => return Ok(()),
    };
    let reader = std::thread::Builder::new()
        .name("document".into())
        .spawn(move || {
            let read = JavaVM::singleton()
                .and_then(|vm| {
                    vm.attach_current_thread(|env| {
                        let file = file(env, &documents, &address);
                        if file.is_err() {
                            env.exception_clear();
                        }
                        file
                    })
                })
                .map_or(Answer::Unreadable, |file| bounded(file, most));
            answer(asked, read);
        });
    if reader.is_err() {
        answer(asked, Answer::Unreadable);
    }
    Ok(())
}

/// Whether the address is of a document some app keeps. A path would be
/// opened with the client's own rights, and could name one of its own files.
fn is_content(env: &mut Env<'_>, address: &JObject<'_>) -> Result<bool> {
    let scheme = env
        .call_method(
            address,
            jni_str!("getScheme"),
            jni_sig!("()Ljava/lang/String;"),
            &[],
        )?
        .l()?;
    if scheme.is_null() {
        return Ok(false);
    }
    let scheme = env.cast_local::<JString>(scheme)?;
    Ok(scheme.try_to_string(env)? == "content")
}

/// Asks the app that keeps the document for it, to read.
fn file(
    env: &mut Env<'_>,
    documents: &Global<JObject<'static>>,
    address: &Global<JObject<'static>>,
) -> Result<File> {
    let read = env.new_string("r")?;
    let handle = env
        .call_method(
            documents,
            jni_str!("openFileDescriptor"),
            jni_sig!("(Landroid/net/Uri;Ljava/lang/String;)Landroid/os/ParcelFileDescriptor;"),
            &[JValue::Object(address.as_ref()), JValue::Object(&read)],
        )?
        .l()?;
    if handle.is_null() {
        return Err(jni::errors::Error::NullPtr("no document"));
    }
    let handle = env
        .call_method(&handle, jni_str!("detachFd"), jni_sig!("()I"), &[])?
        .i()?;
    // SAFETY: `detachFd` gives the open descriptor away, so it is this
    // file's alone to close.
    Ok(unsafe { File::from_raw_fd(handle) })
}
