//! What Android tells the client's activity, and `NativeActivity` keeps to
//! itself: the link it was opened with, the document the player chose, the
//! system's warning about memory and its own end.
//!
//! The package's one class (`baylee-dev`, `mobile_release/android/dex.rs`)
//! has these methods and nothing in them; Android finds their bodies here by
//! their names. Android calls them on its own thread: before the game is
//! up, while it sleeps, and as often as it likes. So each only leaves what it
//! was told in a static the game looks into, and none of them can fail in a
//! way Java would see.
//!
//! What an intent carries is a stranger's: any app and any page can send
//! one. A link's length is asked before it is copied, only a `baylee:` link
//! is taken, and it goes the way every link goes ([`crate::links`]): read
//! strictly, and followed only when the player says so.
// PLATFORM(android): Java calls these.

use baylee_client_core::deeplink;
use jni::{
    Env, EnvUnowned,
    errors::{LogErrorAndDefault, Result},
    jni_sig, jni_str,
    objects::{JObject, JString, JValue},
    sys::jint,
};
use std::time::Duration;

/// `Intent.FLAG_ACTIVITY_LAUNCHED_FROM_HISTORY`: the player came back from
/// the list of recent apps, and the intent is the one of last time.
const FROM_HISTORY: jint = 0x0010_0000;

/// `ComponentCallbacks2.TRIM_MEMORY_UI_HIDDEN`: the client left the screen,
/// which it knows by itself and which says nothing about memory.
const UI_HIDDEN: jint = 20;

/// The activity begins. The link comes first: what follows starts the game.
#[unsafe(no_mangle)]
pub extern "system" fn Java_app_baylee_client_BayleeActivity_onCreate<'local>(
    mut env: EnvUnowned<'local>,
    activity: JObject<'local>,
    saved: JObject<'local>,
) {
    env.with_env(|env| {
        // Android brings a client it ended back with the intent of its
        // first start; the player followed that link long ago.
        if saved.is_null() {
            quietly(env, |env| {
                let intent = env
                    .call_method(
                        &activity,
                        jni_str!("getIntent"),
                        jni_sig!("()Landroid/content/Intent;"),
                        &[],
                    )?
                    .l()?;
                follow(env, &intent)
            });
        }
        // Whatever this throws is Android's to see, as without this class.
        env.call_nonvirtual_method(
            &activity,
            jni_str!("android/app/NativeActivity"),
            jni_str!("onCreate"),
            jni_sig!("(Landroid/os/Bundle;)V"),
            &[JValue::Object(&saved)],
        )?;
        Ok::<_, jni::errors::Error>(())
    })
    .resolve::<LogErrorAndDefault>();
}

/// How long the end of the activity waits for the game's last frame. Android
/// calls an app hung after five seconds.
const LAST_FRAME: Duration = Duration::from_secs(2);

/// The activity is over: the player quit, or Android took it away. The
/// process goes with it. Android would keep it for the next start, but a
/// process draws one game (`winit` makes one event loop), and `NativeActivity`
/// would wait here, on Android's thread, for a game that was not told to end.
///
/// The game lost the screen before this, and writes what it holds in the
/// frame after ([`crate::leaving`]). That frame may still be under way.
#[unsafe(no_mangle)]
pub extern "system" fn Java_app_baylee_client_BayleeActivity_onDestroy<'local>(
    mut env: EnvUnowned<'local>,
    activity: JObject<'local>,
) {
    env.with_env(|env| {
        if !crate::leaving::wait_until_put_away(LAST_FRAME) {
            bevy::log::warn!("activity: over before the game's last frame");
        }
        quietly(env, |env| {
            let process = jni_str!("android/os/Process");
            let own = env
                .call_static_method(process, jni_str!("myPid"), jni_sig!("()I"), &[])?
                .i()?;
            env.call_static_method(
                process,
                jni_str!("killProcess"),
                jni_sig!("(I)V"),
                &[JValue::Int(own)],
            )?;
            Ok(())
        });
        env.call_nonvirtual_method(
            &activity,
            jni_str!("android/app/NativeActivity"),
            jni_str!("onDestroy"),
            jni_sig!("()V"),
            &[],
        )?;
        Ok::<_, jni::errors::Error>(())
    })
    .resolve::<LogErrorAndDefault>();
}

/// The client runs, and was opened again: from its icon or by a link.
#[unsafe(no_mangle)]
pub extern "system" fn Java_app_baylee_client_BayleeActivity_onNewIntent<'local>(
    mut env: EnvUnowned<'local>,
    _activity: JObject<'local>,
    intent: JObject<'local>,
) {
    env.with_env(|env| {
        quietly(env, |env| follow(env, &intent));
        Ok::<_, jni::errors::Error>(())
    })
    .resolve::<LogErrorAndDefault>();
}

/// The player chose a document, or none ([`crate::filepick`]).
#[unsafe(no_mangle)]
pub extern "system" fn Java_app_baylee_client_BayleeActivity_onActivityResult<'local>(
    mut env: EnvUnowned<'local>,
    activity: JObject<'local>,
    request: jint,
    result: jint,
    intent: JObject<'local>,
) {
    env.with_env(|env| {
        quietly(env, |env| {
            crate::filepick::dialog::picked(env, &activity, request, result, &intent)
        });
        Ok::<_, jni::errors::Error>(())
    })
    .resolve::<LogErrorAndDefault>();
}

/// The system is short of memory ([`crate::memory`]).
#[unsafe(no_mangle)]
pub extern "system" fn Java_app_baylee_client_BayleeActivity_onTrimMemory<'local>(
    mut env: EnvUnowned<'local>,
    activity: JObject<'local>,
    level: jint,
) {
    env.with_env(|env| {
        if level != UI_HIDDEN {
            crate::memory::warned();
        }
        env.call_nonvirtual_method(
            &activity,
            jni_str!("android/app/Activity"),
            jni_str!("onTrimMemory"),
            jni_sig!("(I)V"),
            &[JValue::Int(level)],
        )?;
        Ok::<_, jni::errors::Error>(())
    })
    .resolve::<LogErrorAndDefault>();
}

/// Runs `action` and lets what it throws end here.
fn quietly(env: &mut Env<'_>, action: impl FnOnce(&mut Env<'_>) -> Result<()>) {
    if let Err(error) = action(env) {
        env.exception_clear();
        bevy::log::warn!("activity: {error}");
    }
}

/// Hands the link of an intent on, if it carries one of ours.
fn follow(env: &mut Env<'_>, intent: &JObject<'_>) -> Result<()> {
    if intent.is_null() {
        return Ok(());
    }
    let flags = env
        .call_method(intent, jni_str!("getFlags"), jni_sig!("()I"), &[])?
        .i()?;
    if flags & FROM_HISTORY != 0 {
        return Ok(());
    }
    let link = env
        .call_method(
            intent,
            jni_str!("getDataString"),
            jni_sig!("()Ljava/lang/String;"),
            &[],
        )?
        .l()?;
    if link.is_null() {
        return Ok(());
    }
    let link = env.cast_local::<JString>(link)?;
    // A link is ASCII, so its length in Java is its length here. A longer
    // text is not even copied.
    let length = env
        .call_method(&link, jni_str!("length"), jni_sig!("()I"), &[])?
        .i()?;
    if usize::try_from(length).is_ok_and(|length| length <= deeplink::MAX_LEN) {
        let link = link.try_to_string(env)?;
        if link
            .strip_prefix(deeplink::SCHEME)
            .is_some_and(|rest| rest.starts_with(':'))
        {
            crate::links::arrived(link);
        }
    }
    Ok(())
}
